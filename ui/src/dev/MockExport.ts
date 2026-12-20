import { MOCK_EXPORT } from "../constants/mock";
import { MINUTES_PER_HOUR } from "../constants/time";
import { ReportsCopy } from "../services/ReportsCopy";
import type { ExportOptionKey } from "../types/generated/ExportOptionKey";
import type { ExportPreview } from "../types/generated/ExportPreview";
import type { ExportRequest } from "../types/generated/ExportRequest";
import type { ExportSaved } from "../types/generated/ExportSaved";
import type { GroupView } from "../types/generated/GroupView";
import type { PagePreview } from "../types/generated/PagePreview";
import type { CellTone } from "../types/generated/CellTone";
import type { PreviewChart } from "../types/generated/PreviewChart";
import type { PreviewRow } from "../types/generated/PreviewRow";
import type { PreviewTable } from "../types/generated/PreviewTable";
import type { ReportKpis } from "../types/generated/ReportKpis";
import type { ReportView } from "../types/generated/ReportView";
import type { DurationKpi } from "../types/generated/DurationKpi";
import { MockDuration } from "./MockDuration";
import type { MockDb } from "./MockDb";
import { MockPeriods } from "./MockPeriods";
import { MockExportCopy } from "./MockExportCopy";
import type { MockReport } from "./MockReport";
import { MockWeekChart } from "./MockWeekChart";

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
      request.kind === "weekly" ? this.weeks(view) : null,
      wants("salary") ? this.hours(view) : null,
      wants("salary") ? this.pay(view) : null,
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

  private weeks(view: ReportView): PreviewTable {
    const { columns, totals, total } = view.weekly;
    const rows = columns.map((week, index) =>
      this.row([week, MockDuration.printed(totals[index])]),
    );
    rows.push(
      this.row([MOCK_EXPORT.weekTotalLabel, MockDuration.printed(total)], { strong: true }),
    );
    const chart = columns.length <= MOCK_EXPORT.chartMaxBars ? this.chart(view) : null;
    const table = this.table(chart ? MOCK_EXPORT.chartTitle : null, MOCK_EXPORT.weekColumns, rows);
    return { ...table, header: true, chart };
  }

  private chart(view: ReportView): PreviewChart {
    const chart = MockWeekChart.of(view.weekly);
    return {
      ...chart,
      bars: chart.bars.map((bar) => ({ ...bar, value: MockDuration.printed(bar.value) })),
      total: MockDuration.printed(chart.total),
    };
  }

  private hours(view: ReportView): PreviewTable {
    const { kpis } = view;
    const labels = MOCK_EXPORT.statementLabels;
    return this.table(MOCK_EXPORT.sectionTitles.hours, MOCK_EXPORT.statementColumns, [
      this.row([labels.required, this.duration(kpis.required)]),
      this.row([labels.worked, MockDuration.printed(view.total_hours)]),
      this.row([kpis.difference_label, this.duration(kpis.difference)], {
        tones: ["plain", this.differenceTone(kpis.difference, kpis.difference_tone)],
      }),
    ]);
  }

  private pay(view: ReportView): PreviewTable {
    const { salary } = view.kpis;
    const labels = MOCK_EXPORT.statementLabels;
    const money = `${salary.prefix}${salary.amount}${salary.suffix}`;
    return this.table(MOCK_EXPORT.sectionTitles.pay, MOCK_EXPORT.statementColumns, [
      this.row([labels.rate, view.hourly_rate]),
      this.row([labels.due, money], { due: true }),
    ]);
  }

  private differenceTone(difference: DurationKpi, tone: ReportKpis["difference_tone"]): CellTone {
    if (difference.hours === "0" && difference.minutes === null) return "plain";
    return tone === "danger" ? "missing" : "extra";
  }

  private groups(view: ReportView, request: ExportRequest): PreviewTable {
    const column = ReportsCopy.groupColumn(request.group_by);
    return this.table(
      null,
      [column, MOCK_EXPORT.columns.hours, MOCK_EXPORT.columns.share],
      view.groups.map((group) =>
        this.row([group.name, MockDuration.printed(group.hours), group.share]),
      ),
    );
  }

  private entries(view: ReportView): PreviewTable {
    const shown = view.detail.rows.slice(0, MOCK_EXPORT.previewEntries);
    const rest = view.detail.total_count - shown.length;
    const [date, description, project, duration] = MOCK_EXPORT.entryColumns;
    const table = this.table(
      null,
      [date, description, project, duration],
      shown.map((row) =>
        this.row([
          row.date,
          row.description,
          row.entry.project_name,
          MockDuration.printed(row.duration),
        ]),
      ),
    );
    return { ...table, note: rest > 0 ? MockExportCopy.more(rest) : null };
  }

  private table(
    title: string | null,
    headers: readonly string[],
    rows: PreviewRow[],
  ): PreviewTable {
    const width = Math.floor(100 / headers.length);
    return {
      title,
      header: title !== null || headers.length > 2,
      columns: headers.map((header, index) => ({ header, right: index > 0, width })),
      rows,
      note: null,
      chart: null,
    };
  }

  private row(cells: string[], patch: Partial<PreviewRow> = {}): PreviewRow {
    return { cells, strong: false, due: false, tones: cells.map(() => "plain"), ...patch };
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
    return MockDuration.printed(`${kpi.sign}${kpi.hours}:${kpi.minutes ?? "00"}`);
  }

  /** `150:45` as `150.75`. */
  private decimal(hours: string): string {
    const [whole, minutes] = hours.split(":").map(Number);
    return (whole + minutes / MINUTES_PER_HOUR).toFixed(2);
  }
}
