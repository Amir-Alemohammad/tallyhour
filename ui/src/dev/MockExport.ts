import { MOCK_EXPORT } from "../constants/mock";
import { MINUTES_PER_HOUR } from "../constants/time";
import { ReportsCopy } from "../services/ReportsCopy";
import type { ExportOptionKey } from "../types/generated/ExportOptionKey";
import type { ExportPreview } from "../types/generated/ExportPreview";
import type { ExportRequest } from "../types/generated/ExportRequest";
import type { ExportSaved } from "../types/generated/ExportSaved";
import type { GroupView } from "../types/generated/GroupView";
import type { PagePreview } from "../types/generated/PagePreview";
import type { PreviewTable } from "../types/generated/PreviewTable";
import type { ReportView } from "../types/generated/ReportView";
import type { DurationKpi } from "../types/generated/DurationKpi";
import type { MockDb } from "./MockDb";
import { MockPeriods } from "./MockPeriods";
import { MockExportCopy } from "./MockExportCopy";
import type { MockReport } from "./MockReport";

/**
 * The export dialog's preview and save over the mock report: sanctioned Rust-authoritative
 * duplicate (ruling F12) of `ExportService`, `ExportFileName` and the preview builders, only for
 * the dev mock. It keeps to the rules the UI shows; every format previews the same tables.
 */
export class MockExport {
  constructor(
    private readonly db: MockDb,
    private readonly report: MockReport,
  ) {}

  preview(request: ExportRequest): ExportPreview {
    const view = this.view(request);
    const locked: ExportOptionKey | null = MOCK_EXPORT.locked[request.kind];
    const base = { file_name: this.fileName(request), locked };
    if (request.format === "pdf") return { ...base, page: this.page(request, view), text: null };
    return { ...base, page: null, text: this.text(request, view) };
  }

  save(request: ExportRequest): ExportSaved {
    const fileName = this.fileName(request);
    return { file_name: fileName, path: `${MOCK_EXPORT.downloads}${fileName}` };
  }

  private view(request: ExportRequest): ReportView {
    return this.report.view({
      period: request.period,
      filter: request.filter,
      group_by: request.group_by,
      detail_limit: MOCK_EXPORT.detailLimit,
    });
  }

  private fileName(request: ExportRequest): string {
    const name = request.kind === "salary" ? MOCK_EXPORT.salaryReport : request.kind;
    const { start, end } = request.period;
    return `tallyhour-${name}-${start}_${end}.${request.format}`;
  }

  private page(request: ExportRequest, view: ReportView): PagePreview {
    const settings = this.db.settings;
    const wants = (key: ExportOptionKey) =>
      MOCK_EXPORT.locked[request.kind] === key || request.options[key];
    const tables = [
      wants("salary") ? this.statement(view) : null,
      wants("groups") ? this.groups(view, request) : null,
      wants("entries") ? this.entries(view) : null,
    ].filter((table): table is PreviewTable => table !== null);
    return {
      title: MOCK_EXPORT.titles[request.kind],
      period_label: MockPeriods.view(MockPeriods.parse(request.period)).label,
      employee: settings.your_name,
      manager_line: settings.manager_name ? MockExportCopy.managerLine(settings.manager_name) : "",
      filters: null,
      tables,
      signature: request.options.signature ? [...MOCK_EXPORT.signature] : [],
      footer: MockExportCopy.footer(view.hourly_rate),
    };
  }

  private statement(view: ReportView): PreviewTable {
    const { kpis } = view;
    const labels = MOCK_EXPORT.statementLabels;
    const money = `${kpis.salary.prefix}${kpis.salary.amount}${kpis.salary.suffix}`;
    return this.table(
      null,
      MOCK_EXPORT.statementColumns,
      [
        [labels.required, this.duration(kpis.required)],
        [labels.worked, view.total_hours],
        [kpis.difference_label, this.duration(kpis.difference)],
        [labels.rate, view.hourly_rate],
        [labels.due, money],
      ],
      [MOCK_EXPORT.dueRow],
    );
  }

  private groups(view: ReportView, request: ExportRequest): PreviewTable {
    const noun = ReportsCopy.groupNoun(request.group_by);
    const column = ReportsCopy.groupColumn(request.group_by);
    return this.table(
      MockExportCopy.groupsTitle(noun),
      [column, MOCK_EXPORT.columns.hours, MOCK_EXPORT.columns.share],
      view.groups.map((group) => [group.name, group.hours, group.share]),
    );
  }

  private entries(view: ReportView): PreviewTable {
    const shown = view.detail.rows.slice(0, MOCK_EXPORT.previewEntries);
    const rest = view.detail.total_count - shown.length;
    const [date, description, project, duration] = MOCK_EXPORT.entryColumns;
    const table = this.table(
      null,
      [date, description, project, duration],
      shown.map((row) => [row.date, row.description, row.entry.project_name, row.duration]),
    );
    return { ...table, note: rest > 0 ? MockExportCopy.more(rest) : null };
  }

  private table(
    title: string | null,
    headers: readonly string[],
    rows: string[][],
    strong: number[] = [],
  ): PreviewTable {
    const width = Math.floor(100 / headers.length);
    return {
      title,
      header: title !== null || headers.length > 2,
      columns: headers.map((header, index) => ({ header, right: index > 0, width })),
      rows: rows.map((cells, index) => ({ cells, strong: strong.includes(index) })),
      note: null,
    };
  }

  private text(request: ExportRequest, view: ReportView): string {
    const lines =
      request.format === "json"
        ? this.json(request, view).split("\n")
        : request.format === "csv"
          ? this.csv(request, view)
          : this.sheets(request);
    const capped = lines.slice(0, MOCK_EXPORT.previewLines);
    if (lines.length > capped.length) capped.push(MOCK_EXPORT.truncated);
    return capped.join("\n");
  }

  private csv(request: ExportRequest, view: ReportView): string[] {
    const column = ReportsCopy.groupColumn(request.group_by);
    const header = [column, ...MOCK_EXPORT.csvColumns].join(",");
    return [header, ...view.groups.map((group) => this.csvRow(group)), ""];
  }

  private csvRow(group: GroupView): string {
    const name = /[",\n]/.test(group.name) ? `"${group.name.replace(/"/g, '""')}"` : group.name;
    const entries = Number.parseInt(group.sub, 10);
    return [name, entries, group.hours, this.decimal(group.hours), group.share].join(",");
  }

  private json(request: ExportRequest, view: ReportView): string {
    return JSON.stringify(
      {
        schema: MOCK_EXPORT.schema,
        period: request.period,
        group_by: request.group_by,
        worked: view.total_hours,
        groups: view.groups.map((group) => ({
          name: group.name,
          hours: group.hours,
          share: group.share,
        })),
        entries: view.detail.rows.map((row) => ({
          date: row.date,
          description: row.description,
          duration: row.duration,
        })),
      },
      null,
      MOCK_EXPORT.jsonIndent,
    );
  }

  private sheets(request: ExportRequest): string[] {
    const column = ReportsCopy.groupColumn(request.group_by);
    return [
      MockExportCopy.sheetOutline(MOCK_EXPORT.sheets.summary, MOCK_EXPORT.statementColumns),
      MockExportCopy.sheetOutline(`${column}s`, [column, ...MOCK_EXPORT.csvColumns]),
      MockExportCopy.sheetOutline(MOCK_EXPORT.sheets.entries, MOCK_EXPORT.entryColumns),
    ];
  }

  private duration(kpi: DurationKpi): string {
    return `${kpi.sign}${kpi.hours}:${kpi.minutes ?? "00"}`;
  }

  /** `150:45` as `150.75`. */
  private decimal(hours: string): string {
    const [whole, minutes] = hours.split(":").map(Number);
    return (whole + minutes / MINUTES_PER_HOUR).toFixed(2);
  }
}
