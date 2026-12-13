import { MOCK_RESTORE } from "../constants/mock";
import type { FigureRow } from "../types/generated/FigureRow";
import type { RestoreDone } from "../types/generated/RestoreDone";
import type { RestorePreview } from "../types/generated/RestorePreview";
import { MockDataCopy } from "./MockDataCopy";
import { MockDays } from "./MockDays";
import type { MockDb } from "./MockDb";

/**
 * The restore commands over the mock tables: a sanctioned Rust-authoritative duplicate
 * (ruling F12) of `RestoreService`, only for the dev mock. The mock reads no file: the backup
 * picked is the data it already holds, so a restore leaves the data unchanged.
 */
export class MockRestore {
  constructor(
    private readonly db: MockDb,
    private readonly now: () => number,
  ) {}

  /** Figures of the current data, as if it were the backup picked. */
  pick(): RestorePreview {
    return {
      file_name: MockDataCopy.backupName(new Date(this.now())),
      figures: this.figures(),
      warning: MockDataCopy.restoreWarning(this.db.entries.length),
    };
  }

  /** Names the safety copy and changes nothing. */
  confirm(): RestoreDone {
    const copy = MockDataCopy.safetyCopyName(new Date(this.now()));
    return { safety_copy: copy, message: `${MOCK_RESTORE.donePrefix}${copy}` };
  }

  cancel(): null {
    return null;
  }

  private figures(): FigureRow[] {
    const labels = MOCK_RESTORE.figures;
    const entries = this.db.entries;
    return [
      MockDataCopy.row(labels.made, MockDataCopy.madeAt(new Date(this.now()))),
      MockDataCopy.countRow(labels.entries, entries.length),
      MockDataCopy.countRow(labels.projects, this.db.projects.length),
      MockDataCopy.countRow(labels.tags, this.db.tags.length),
      MockDataCopy.countRow(labels.overrides, this.db.overrides.size),
      ...this.datesRow(),
      MockDataCopy.row(
        labels.running,
        this.db.running() === null ? MOCK_RESTORE.no : MOCK_RESTORE.yes,
      ),
    ];
  }

  /** The `Dates` row, left out when there are no entries. */
  private datesRow(): FigureRow[] {
    const starts = this.db.entries.map((entry) => entry.start_utc_ms);
    if (starts.length === 0) return [];
    return [MockDataCopy.row(MOCK_RESTORE.figures.dates, MockDays.rangeLabel(starts))];
  }
}
