import { DEFAULT_EXPORT_OPTIONS } from "../constants/export";
import type { ExportPreview } from "../types/generated/ExportPreview";
import type { ExportRequest } from "../types/generated/ExportRequest";
import type { PagePreview as PagePreviewModel } from "../types/generated/PagePreview";
import type { PreviewColumn } from "../types/generated/PreviewColumn";
import type { PreviewRow } from "../types/generated/PreviewRow";
import type { PreviewTable } from "../types/generated/PreviewTable";

/** The spec's November example as an export preview, shared by the export UI tests. */
export class ExportFixture {
  static preview(patch: Partial<ExportPreview> = {}): ExportPreview {
    return {
      file_name: "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf",
      locked: "salary",
      page: ExportFixture.page(),
      text: null,
      ...patch,
    };
  }

  /** November 2026, every entry, by project: a Summary CSV with the default options. */
  static request(patch: Partial<ExportRequest> = {}): ExportRequest {
    return {
      period: { start: "2026-11-01", end: "2026-11-30" },
      filter: { project_id: null, tag_id: null, billable: "any" },
      group_by: "project",
      format: "csv",
      kind: "summary",
      options: DEFAULT_EXPORT_OPTIONS,
      ...patch,
    };
  }

  static page(): PagePreviewModel {
    return {
      title: "Salary statement",
      period_label: "Nov 1 – Nov 30, 2026",
      employee: "Alex Doe",
      manager_line: "To: Sam Lee",
      filters: null,
      tables: [ExportFixture.hours(), ExportFixture.pay(), ExportFixture.projects()],
      signature: ["Employee signature", "Manager approval"],
      footer: "Made with Tallyhour · rate $17.93/h · exact times",
    };
  }

  private static hours() {
    return ExportFixture.items("Hours", [
      ExportFixture.row(["Required hours", "145h 00m"]),
      ExportFixture.row(["Worked hours", "150h 45m"]),
      ExportFixture.row(["Extra hours", "+5h 45m"], { tones: ["plain", "extra"] }),
    ]);
  }

  private static pay() {
    return ExportFixture.items("Pay", [
      ExportFixture.row(["Effective hourly rate", "$17.93"]),
      ExportFixture.row(["Salary due", "$2,703.10"], { due: true }),
    ]);
  }

  private static items(title: string, rows: PreviewRow[]): PreviewTable {
    return {
      title,
      header: false,
      columns: [ExportFixture.column("Item", false, 70), ExportFixture.column("Value", true, 30)],
      rows,
      note: null,
      chart: null,
    };
  }

  private static projects(): PreviewTable {
    return {
      title: "Hours by project",
      header: true,
      columns: [
        ExportFixture.column("Project", false, 56),
        ExportFixture.column("Hours", true, 22),
        ExportFixture.column("Share", true, 22),
      ],
      rows: [
        ExportFixture.row(["No project", "82h 10m", "54.5 %"]),
        ExportFixture.row(["Platform API", "68h 35m", "45.5 %"]),
      ],
      note: null,
      chart: null,
    };
  }

  /** The weekly report's week table drawn as a chart: three weeks, 27:10 the tallest. */
  static weekChartTable(): PreviewTable {
    return {
      title: "Hours by week",
      header: true,
      columns: [ExportFixture.column("Week", false, 70), ExportFixture.column("Hours", true, 30)],
      rows: [ExportFixture.row(["Nov 2–8", "27h 10m"])],
      note: null,
      chart: {
        bars: [
          { label: "Nov 2–8", value: "0h 00m", percent: 0 },
          { label: "Nov 9–15", value: "27h 10m", percent: 100 },
          { label: "Nov 16–22", value: "13h 35m", percent: 50 },
        ],
        total_label: "Total",
        total: "40h 45m",
      },
    };
  }

  private static column(header: string, right: boolean, width: number): PreviewColumn {
    return { header, right, width };
  }

  static row(cells: string[], patch: Partial<PreviewRow> = {}): PreviewRow {
    return {
      cells,
      strong: false,
      due: false,
      tones: cells.map(() => "plain"),
      ...patch,
    };
  }
}
