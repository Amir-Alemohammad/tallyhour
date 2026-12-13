import { MOCK_EXPORT, MOCK_IMPORT, MOCK_RESTORE } from "../constants/mock";
import { MS_PER_MINUTE, SATURDAY, SUNDAY } from "../constants/time";
import { DateText } from "../services/DateText";
import type { DateOrder } from "../types/generated/DateOrder";
import type { ExportSaved } from "../types/generated/ExportSaved";
import type { FigureRow } from "../types/generated/FigureRow";
import type { ImportDone } from "../types/generated/ImportDone";
import type { ImportPreview } from "../types/generated/ImportPreview";
import type { RestoreDone } from "../types/generated/RestoreDone";
import type { RestorePreview } from "../types/generated/RestorePreview";
import type { MockSampleRow } from "../types/mock";
import type { MockCatalog } from "./MockCatalog";
import { MockDataCopy } from "./MockDataCopy";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import { MockPeriods } from "./MockPeriods";

/**
 * The Clockify import, backup and restore commands over the mock tables: a sanctioned
 * Rust-authoritative duplicate (ruling F12) of `ImportService`, `BackupService` and
 * `RestoreService`, only for the dev mock. The mock reads no file. It stands in for a fixed
 * sample: three entries on the last three weekdays, project `Clockify import`, tag `imported`,
 * with dates that are ambiguous. A restore leaves the data unchanged.
 */
export class MockData {
  constructor(
    private readonly db: MockDb,
    private readonly catalog: MockCatalog,
    private readonly now: () => number,
  ) {}

  /** The question asked first, because the sample's dates read both ways. */
  pickImport(): ImportPreview {
    return {
      file_name: MOCK_IMPORT.fileName,
      date_order: null,
      order_sample: MOCK_IMPORT.orderSample,
      figures: [],
      new_projects: [],
      new_tags: [],
      skipped_lines: [],
      skipped_more: 0,
      import_label: MOCK_IMPORT.button,
      can_import: false,
    };
  }

  previewImport(order: DateOrder): ImportPreview {
    const fresh = this.freshEntries();
    const any = fresh.length > 0;
    const newProjects = any && this.missingProject() ? [MOCK_IMPORT.project] : [];
    const newTags = any && this.missingTag() ? [MOCK_IMPORT.tag] : [];
    return {
      ...this.pickImport(),
      date_order: order,
      order_sample: null,
      figures: this.importFigures(order, fresh.length, newProjects.length, newTags.length),
      new_projects: newProjects,
      new_tags: newTags,
      import_label: MockDataCopy.importLabel(fresh.length),
      can_import: fresh.length > 0,
    };
  }

  commitImport(order: DateOrder | null): ImportDone {
    if (order === null) throw MockError.invalid(MOCK_IMPORT.pickOrderFirst);
    const fresh = this.freshEntries();
    if (fresh.length === 0) throw MockError.invalid(MOCK_IMPORT.nothingNew);
    const projects = this.missingProject() ? 1 : 0;
    const tags = this.missingTag() ? 1 : 0;
    const project =
      this.catalog.projectNamed(MOCK_IMPORT.project) ??
      this.catalog.createProject(MOCK_IMPORT.project);
    const tag = this.catalog.createTag(MOCK_IMPORT.tag);
    for (const row of fresh) {
      const fields = {
        description: row.description,
        project_id: project.id,
        tag_ids: [tag.id],
        billable: true,
      };
      this.db.insert(fields, row.start, row.end);
    }
    return {
      entries: fresh.length,
      message: MockDataCopy.importDone(fresh.length, projects, tags),
    };
  }

  cancelImport(): null {
    return null;
  }

  saveBackup(): ExportSaved {
    const fileName = MockDataCopy.backupName(new Date(this.now()));
    return { file_name: fileName, path: `${MOCK_EXPORT.downloads}${fileName}` };
  }

  /** Figures of the current data, as if it were the backup picked. */
  pickRestore(): RestorePreview {
    const entries = this.db.entries;
    return {
      file_name: MockDataCopy.backupName(new Date(this.now())),
      figures: this.restoreFigures(),
      warning: MockDataCopy.restoreWarning(entries.length),
    };
  }

  /** Names the safety copy and changes nothing: the mock backup is the data it already holds. */
  confirmRestore(): RestoreDone {
    const copy = MockDataCopy.safetyCopyName(new Date(this.now()));
    return { safety_copy: copy, message: `${MOCK_RESTORE.donePrefix}${copy}` };
  }

  cancelRestore(): null {
    return null;
  }

  private importFigures(
    order: DateOrder,
    entries: number,
    projects: number,
    tags: number,
  ): FigureRow[] {
    const labels = MOCK_IMPORT.figures;
    const sample = this.sample();
    const rows = sample.length;
    const dates = entries > 0 ? this.sampleDates(sample) : null;
    return [
      MockDataCopy.row(
        labels.format,
        `${MOCK_IMPORT.formats[order]}${MOCK_IMPORT.subtitleSeparator}${MOCK_IMPORT.clockStyle}`,
      ),
      MockDataCopy.countRow(labels.rows, rows),
      ...(dates === null ? [] : [MockDataCopy.row(labels.dates, dates)]),
      MockDataCopy.countRow(labels.newEntries, entries),
      MockDataCopy.countRow(labels.existing, rows - entries),
      MockDataCopy.countRow(labels.skipped, 0),
      MockDataCopy.countRow(labels.newProjects, projects),
      MockDataCopy.countRow(labels.newTags, tags),
    ];
  }

  private restoreFigures(): FigureRow[] {
    const labels = MOCK_RESTORE.figures;
    const entries = this.db.entries;
    const starts = entries.map((entry) => DateText.addDays(new Date(entry.start_utc_ms), 0));
    const dates =
      starts.length === 0
        ? []
        : [
            MockDataCopy.row(
              labels.dates,
              MockPeriods.label(
                new Date(Math.min(...starts.map(Number))),
                new Date(Math.max(...starts.map(Number))),
              ),
            ),
          ];
    return [
      MockDataCopy.row(labels.made, MockDataCopy.madeAt(new Date(this.now()))),
      MockDataCopy.countRow(labels.entries, entries.length),
      MockDataCopy.countRow(labels.projects, this.db.projects.length),
      MockDataCopy.countRow(labels.tags, this.db.tags.length),
      MockDataCopy.countRow(labels.overrides, this.db.overrides.size),
      ...dates,
      MockDataCopy.row(
        labels.running,
        this.db.running() === null ? MOCK_RESTORE.no : MOCK_RESTORE.yes,
      ),
    ];
  }

  /** The sample entries on the last three weekdays before today, newest day first. */
  private sample(): MockSampleRow[] {
    const days = this.lastWeekdays();
    return MOCK_IMPORT.entries.map((row, index) => {
      const start = days[index].getTime() + row.startMinute * MS_PER_MINUTE;
      return { description: row.description, start, end: start + row.minutes * MS_PER_MINUTE };
    });
  }

  /** The sample rows not yet stored, matched by description and start. */
  private freshEntries(): MockSampleRow[] {
    return this.sample().filter(
      (row) =>
        !this.db.entries.some(
          (e) => e.description === row.description && e.start_utc_ms === row.start,
        ),
    );
  }

  private sampleDates(rows: MockSampleRow[]): string {
    const days = rows.map((row) => DateText.addDays(new Date(row.start), 0).getTime());
    return MockPeriods.label(new Date(Math.min(...days)), new Date(Math.max(...days)));
  }

  private lastWeekdays(): Date[] {
    const today = DateText.addDays(new Date(this.now()), 0);
    const days: Date[] = [];
    for (let back = 1; days.length < MOCK_IMPORT.entries.length; back++) {
      const day = DateText.addDays(today, -back);
      if (day.getDay() !== SATURDAY && day.getDay() !== SUNDAY) days.push(day);
    }
    return days;
  }

  private missingProject(): boolean {
    return this.catalog.projectNamed(MOCK_IMPORT.project) === undefined;
  }

  private missingTag(): boolean {
    return !this.db.tags.some((t) => t.name.toLowerCase() === MOCK_IMPORT.tag.toLowerCase());
  }
}
