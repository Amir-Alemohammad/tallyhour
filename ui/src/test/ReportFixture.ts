import type { ChartBarView } from "../types/generated/ChartBarView";
import type { DetailRowView } from "../types/generated/DetailRowView";
import type { EntryView } from "../types/generated/EntryView";
import type { ReportView } from "../types/generated/ReportView";

/** The spec's November example as a `ReportView`, shared by the Reports UI tests. */
export class ReportFixture {
  static view(patch: Partial<ReportView> = {}): ReportView {
    return {
      period: { start: "2026-11-01", end: "2026-11-30", label: "Nov 1 – Nov 30, 2026" },
      entry_count: 27,
      empty: false,
      kpis: ReportFixture.kpis(),
      hourly_rate: "$17.93",
      chart: ReportFixture.chart(),
      groups: [
        {
          key: "1",
          name: "Platform API",
          color: "#4C8DFF",
          sub: "27 entries",
          hours: "150:45",
          share: "100.0%",
          value: "$2,703.10",
        },
      ],
      total_hours: "150:45",
      total_value: "$2,703.10",
      detail: {
        rows: [
          ReportFixture.detailRow(1, "Rate limiter for public API"),
          ReportFixture.detailRow(2, ""),
        ],
        total_count: 71,
        count_label: "71 entries",
        has_more: true,
      },
      weekly: {
        columns: ["Nov 2–8", "Nov 9–15"],
        rows: [
          {
            key: "1",
            name: "Platform API",
            color: "#4C8DFF",
            cells: [
              { text: "8:00", empty: false },
              { text: "0:00", empty: true },
            ],
            total: "8:00",
          },
        ],
        totals: ["8:00", "0:00"],
        total: "8:00",
      },
      options: {
        all_hours: "150:45",
        projects: [{ id: 1, name: "Platform API", color: "#4C8DFF", hours: "150:45" }],
        tags: [{ id: 1, name: "backend", color: null, hours: "150:45" }],
      },
      ...patch,
    };
  }

  private static kpis(): ReportView["kpis"] {
    return {
      worked: { sign: "", hours: "150", minutes: "45" },
      worked_note: "27 entries · 104% of required",
      progress_percent: 100,
      met: true,
      required: { sign: "", hours: "145", minutes: null },
      required_note: {
        text: "145h · default",
        month: "2026-11",
        month_label: "Nov 2026",
        hours: 145,
        overridden: false,
      },
      difference_label: "Extra hours",
      difference: { sign: "+", hours: "5", minutes: "45" },
      difference_tone: "warn",
      difference_note: "Paid at 1×",
      salary: { prefix: "$", amount: "2,703.10", suffix: "" },
      salary_note: "Monthly salary, overtime at 1×",
    };
  }

  private static chart(): ReportView["chart"] {
    const bars: ChartBarView[] = Array.from({ length: 30 }, (_, index) => ({
      label: `Nov ${index + 1}`,
      tip: `Nov ${index + 1}: 0:00`,
      height_percent: "0.0",
      tone: "ok",
    }));
    bars[1] = { label: "Nov 2", tip: "Nov 2: 8:00", height_percent: "92.3", tone: "ok" };
    return {
      title: "Hours per day",
      target: "6:54",
      target_percent: "79.6",
      bars,
      ticks: ["Nov 1", "Nov 8", "Nov 15", "Nov 22", "Nov 29"],
    };
  }

  private static detailRow(id: number, description: string): DetailRowView {
    const entry: EntryView = {
      id,
      description,
      project_id: 1,
      project_name: "Platform API",
      project_color: "#4C8DFF",
      tag_ids: [1],
      tag_names: ["backend"],
      billable: true,
      start_utc_ms: 1_793_600_400_000 + id * 3_600_000,
      end_utc_ms: 1_793_600_400_000 + id * 3_600_000 + 3_600_000,
      date: "2026-11-02",
      from: "09:00",
      to: "10:00",
      minutes: 60,
      range_label: "09:00 – 10:00",
      duration_label: "1:00",
    };
    return {
      entry,
      date: "Nov 2",
      description: description === "" ? "(no description)" : description,
      description_muted: description === "",
      tags: "backend",
      duration: "1:00",
    };
  }
}
