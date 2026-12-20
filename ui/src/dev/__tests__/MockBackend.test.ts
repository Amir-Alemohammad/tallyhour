import { describe, expect, it } from "vitest";
import { COMMANDS } from "../../constants/commands";
import { MOCK_IDLE_STALE } from "../../constants/mock";
import { DateText } from "../../services/DateText";
import { BlockClusters } from "../../test/BlockClusters";
import { ExportFixture } from "../../test/ExportFixture";
import type { CalendarWeekView } from "../../types/generated/CalendarWeekView";
import type { EntryView } from "../../types/generated/EntryView";
import type { ExportPreview } from "../../types/generated/ExportPreview";
import type { ExportSaved } from "../../types/generated/ExportSaved";
import type { ImportDone } from "../../types/generated/ImportDone";
import type { ImportPreview } from "../../types/generated/ImportPreview";
import type { PeriodView } from "../../types/generated/PeriodView";
import type { PresetView } from "../../types/generated/PresetView";
import type { ProjectsPage } from "../../types/generated/ProjectsPage";
import type { RecentEntries } from "../../types/generated/RecentEntries";
import type { ReportFilterInput } from "../../types/generated/ReportFilterInput";
import type { ReportView } from "../../types/generated/ReportView";
import type { RestoreDone } from "../../types/generated/RestoreDone";
import type { RestorePreview } from "../../types/generated/RestorePreview";
import type { SalaryPreview } from "../../types/generated/SalaryPreview";
import type { SettingsForm } from "../../types/generated/SettingsForm";
import type { SettingsSaveResult } from "../../types/generated/SettingsSaveResult";
import type { TagRowView } from "../../types/generated/TagRowView";
import { MockBackend } from "../MockBackend";
import { MockPeriods } from "../MockPeriods";

type CommandName = (typeof COMMANDS)[keyof typeof COMMANDS];

const NOW = new Date(2026, 11, 11, 10, 24).getTime();
const backend = () => new MockBackend(() => NOW);

const fields = { description: "x", project_id: 1, tag_ids: [1], billable: true };
const SEED_FORM: SettingsForm = {
  pay_mode: "monthly",
  currency: "USD",
  amount: "2600",
  required_hours: "145",
  overtime: "1",
  deduct_missing: true,
  rounding: "off",
  your_name: "",
  manager_name: "",
  idle_prompt: true,
  idle_minutes: "10",
  start_reminder: true,
  reminder_time: "09:30",
  long_timer_warning: true,
  long_timer_hours: "10",
  show_in_top_bar: true,
};
const projectInput = { name: "Ops", color: "#4C8DFF", billable_default: true, estimate_hours: "0" };
const sampleArgs: Partial<Record<CommandName, Record<string, unknown>>> = {
  start_timer: { fields },
  update_running: { fields },
  continue_entry: { id: 1 },
  create_entry: { fields, span: { date: "2026-12-10", from: "09:00", to: "10:00" } },
  update_entry: { id: 1, fields },
  delete_entry: { id: 1 },
  restore_entry: { fields, start_utc_ms: NOW - 7_200_000, end_utc_ms: NOW - 3_600_000 },
  list_recent: { days: 14 },
  [COMMANDS.calendarWeek]: { offset: 0 },
  list_projects: { include_archived: true },
  create_project: { name: "Quick" },
  create_tag: { name: "quick" },
  set_theme: { theme: "light" },
  get_projects_page: { include_archived: true },
  add_project: { input: projectInput },
  edit_project: { id: 1, input: projectInput },
  set_project_archived: { id: 1, archived: true },
  delete_project: { id: 5 },
  delete_tag: { id: 5 },
  save_settings: { form: SEED_FORM },
  set_month_override: { year_month: "2026-11", hours: "120" },
  remove_month_override: { year_month: "2026-11" },
  get_report: {
    query: {
      period: { start: "2026-11-01", end: "2026-11-30" },
      filter: { project_id: null, tag_id: null, billable: "any" },
      group_by: "project",
      detail_limit: 50,
    },
  },
  shift_period: { period: { start: "2026-11-01", end: "2026-11-30" }, direction: 1 },
  export_preview: { request: ExportFixture.request() },
  export_file: { request: ExportFixture.request() },
  import_clockify_preview: { date_order: "day_first" },
  import_clockify_commit: { date_order: "day_first" },
};

/** Only November 2026 entries: 15 days of 10:03, so 150:45 worked ("now" is Dec 11). */
function pricedBackend(): MockBackend {
  const b = new MockBackend(() => NOW, { emptyEntries: true });
  expect((b.handle("list_recent", { days: 3660 }) as RecentEntries).days).toEqual([]);
  expect(b.handle("get_running", {})).toBeNull();
  for (let day = 2; day <= 16; day++) {
    const date = `2026-11-${String(day).padStart(2, "0")}`;
    b.handle("create_entry", { fields, span: { date, from: "09:00", to: "19:03" } });
  }
  return b;
}

const FIXED_NOW = new Date(2026, 11, 13, 12, 0).getTime();
const EMPTY_FILTER: ReportFilterInput = { project_id: null, tag_id: null, billable: "any" };

function lastMonth(b: MockBackend): PeriodView {
  const presets = b.handle("report_presets", {}) as PresetView[];
  return presets.find((p) => p.kind === "lastMonth")!.period;
}

function report(
  b: MockBackend,
  period: PeriodView,
  extra: Partial<{ filter: ReportFilterInput }> = {},
) {
  const query = {
    period,
    filter: EMPTY_FILTER,
    group_by: "project",
    detail_limit: 50,
    ...extra,
  };
  return b.handle("get_report", { query }) as ReportView;
}

const settingsForm = (b: MockBackend) => b.handle("get_settings", {}) as SettingsForm;

describe("MockBackend", () => {
  it("serves the tracker commands consistently", () => {
    const b = new MockBackend(() => new Date(2026, 11, 11, 10, 24).getTime());
    expect((b.handle("get_running", {}) as EntryView).description).toBe(
      "Export spec for salary report",
    );
    const stopped = b.handle("stop_timer", {}) as EntryView;
    expect(stopped.duration_label).toBe("1:24:00");
    const recent = b.handle("list_recent", { days: 14 }) as RecentEntries;
    expect(recent.days[0].label.startsWith("Today · ")).toBe(true);
  });

  it("handles every command in COMMANDS", () => {
    const b = backend();
    for (const name of Object.values(COMMANDS)) {
      let result: unknown;
      let failure: unknown = null;
      try {
        result = b.handle(name, sampleArgs[name] ?? {});
      } catch (thrown) {
        failure = thrown;
      }
      if (failure === null) expect(result, name).not.toBeUndefined();
      else expect(failure, name).toHaveProperty("code");
    }
  });

  it("serves a calendar week with the running block and no hidden overlaps", () => {
    const b = backend();
    const week = b.handle("calendar_week", { offset: 0 }) as CalendarWeekView;
    expect(week.days).toHaveLength(7);
    expect(week.days[0].label).toMatch(/^Mon \d+$/);
    expect(week.days.filter((d) => d.today)).toHaveLength(1);
    expect(week.days.flatMap((d) => d.blocks).filter((x) => x.live !== null)).toHaveLength(1);
    for (const day of week.days) {
      for (const a of day.blocks) {
        expect(a.top).toBeGreaterThanOrEqual(0);
        expect(a.top + a.height).toBeLessThanOrEqual(week.window_minutes);
        for (const c of day.blocks)
          if (a !== c && a.top < c.top + c.height && c.top < a.top + a.height)
            expect(a.column).not.toBe(c.column);
      }
      for (const cluster of BlockClusters.of(day.blocks)) {
        const widths = new Set(cluster.map((x) => x.columns));
        expect(widths.size).toBe(1);
        expect(widths.has(Math.max(...cluster.map((x) => x.column)) + 1)).toBe(true);
      }
    }
    const before = b.handle("calendar_week", { offset: -1 }) as CalendarWeekView;
    expect(before.label).not.toBe(week.label);
    expect(before.days.flatMap((d) => d.blocks).every((x) => x.live === null)).toBe(true);
  });

  it("labels the calendar week, flags today and lists the hour slots", () => {
    const b = backend();
    const week = b.handle("calendar_week", { offset: 0 }) as CalendarWeekView;
    const today = DateText.iso(new Date(NOW));
    expect(week.days.find((d) => d.today)?.date).toBe(today);
    const [monday, sunday] = [week.days[0].date, week.days[6].date];
    expect(week.label).toBe(MockPeriods.label(DateText.parse(monday)!, DateText.parse(sunday)!));
    expect(week.hours).toHaveLength(13);
    expect(week.hours[0]).toEqual({ from: "07:00", to: "08:00" });
    expect(week.hours[12]).toEqual({ from: "19:00", to: "20:00" });
  });

  it("projects page, refused delete and estimate label", () => {
    const b = backend();
    const page = b.handle("get_projects_page", { include_archived: false }) as ProjectsPage;
    const platform = page.rows.find((r) => r.name === "Platform API")!;
    expect(platform.estimate_label).toMatch(/ of 400 h, all time$/);
    expect(page.rows.find((r) => r.name === "Meetings")?.estimate_label).toBeNull();
    expect(() => b.handle("delete_project", { id: platform.id })).toThrow(
      expect.objectContaining({
        code: "project_has_entries",
        message: "It has time entries. Archive it instead.",
      }),
    );
  });

  it("adds, edits, archives and deletes an empty project", () => {
    const b = backend();
    const input = { ...projectInput, name: "Ops", estimate_hours: "10" };
    const added = b.handle("add_project", { input }) as { id: number };
    expect(() => b.handle("add_project", { input: { ...input, name: "ops" } })).toThrow(
      expect.objectContaining({ message: "The name “ops” is already taken" }),
    );
    b.handle("edit_project", { id: added.id, input: { ...input, estimate_hours: "5" } });
    b.handle("set_project_archived", { id: added.id, archived: true });
    const shown = (b.handle("get_projects_page", { include_archived: false }) as ProjectsPage).rows;
    expect(shown.some((r) => r.id === added.id)).toBe(false);
    b.handle("delete_project", { id: added.id });
    const all = (b.handle("get_projects_page", { include_archived: true }) as ProjectsPage).rows;
    expect(all.some((r) => r.id === added.id)).toBe(false);
  });

  it("deleting a tag strips it from entries", () => {
    const b = backend();
    const before = (b.handle("list_tag_rows", {}) as TagRowView[]).find(
      (t) => t.name === "backend",
    )!;
    expect(before.entry_count).toBeGreaterThan(0);
    b.handle("delete_tag", { id: before.id });
    const rows = b.handle("list_tag_rows", {}) as TagRowView[];
    expect(rows.some((t) => t.id === before.id)).toBe(false);
    expect((b.handle("get_running", {}) as EntryView).tag_ids).not.toContain(before.id);
  });

  it("settings refusal, override list and preview", () => {
    const b = backend();
    const form = settingsForm(b);
    const res = b.handle("save_settings", {
      form: { ...form, required_hours: "0" },
    }) as SettingsSaveResult;
    expect(res.error?.field).toBe("required_hours");
    expect(res.form).toEqual(form);
    b.handle("set_month_override", { year_month: "2026-11", hours: "120" });
    expect(b.handle("list_month_overrides", {})).toEqual([{ year_month: "2026-11", hours: 120 }]);
    expect((b.handle("salary_preview", {}) as SalaryPreview).period_label).toContain("Nov");
    expect(b.handle("get_database_path", {})).toBe("~/.local/share/tallyhour/tallyhour.db");
  });

  it("refuses bad amounts and overrides with the Rust messages", () => {
    const b = backend();
    const form = settingsForm(b);
    const refuse = (amount: string) =>
      (b.handle("save_settings", { form: { ...form, amount } }) as SettingsSaveResult).error
        ?.message;
    expect(refuse("2,600")).toBe("Enter a number like 2600 or 18.50");
    expect(refuse("-1")).toBe("Enter an amount of 0 or more");
    expect(refuse("1.23456")).toBe("Use at most 4 decimal places");
    expect(refuse("1000000000001")).toBe("Enter at most 1000000000000");
    expect(refuse("18.50")).toBeUndefined();
    expect(settingsForm(b).amount).toBe("18.5");
    expect(() => b.handle("set_month_override", { year_month: "2026-13", hours: "1" })).toThrow(
      expect.objectContaining({ message: "Pick a month" }),
    );
    expect(() => b.handle("set_month_override", { year_month: "2026-11", hours: "745" })).toThrow(
      expect.objectContaining({ message: "Enter whole hours from 0 to 744" }),
    );
  });

  it("prices overtime and formats money like the Rust preview", () => {
    const b = pricedBackend();
    const form = settingsForm(b);
    const preview = () => b.handle("salary_preview", {}) as SalaryPreview;
    expect(preview()).toMatchObject({
      period_label: "Nov 1 – Nov 30, 2026",
      worked: "150:45",
      required: "145:00",
      hourly_rate: "$17.93",
      regular_label: "Salary for hours worked (up to required)",
      regular_pay: "$2,600.00",
      overtime_hours: "5:45",
      overtime_factor: "1×",
      overtime_pay: "$103.10",
      total: "$2,703.10",
    });
    b.handle("save_settings", {
      form: { ...form, pay_mode: "hourly", currency: "EUR", amount: "1234.5", overtime: "1.5" },
    });
    b.handle("set_month_override", { year_month: "2026-11", hours: "0" });
    expect(preview()).toMatchObject({
      required: "0:00",
      hourly_rate: "€1,234.50",
      regular_label: "Regular pay",
      regular_pay: "€0.00",
      overtime_hours: "150:45",
      overtime_factor: "1.5×",
      overtime_pay: "€279,151.31",
      total: "€279,151.31",
    });
    b.handle("save_settings", { form: { ...form, pay_mode: "hourly", amount: "10.005" } });
    expect(preview().hourly_rate).toBe("$10.01");
    b.handle("save_settings", {
      form: { ...form, pay_mode: "hourly", currency: "IRT", amount: "10" },
    });
    expect(preview().hourly_rate).toBe("10 IRT");
  });

  it("serves a last-month report whose parts agree", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const presets = b.handle("report_presets", {}) as PresetView[];
    expect(presets.map((p) => p.label)).toEqual([
      "Today",
      "Yesterday",
      "This week",
      "Last week",
      "This month",
      "Last month",
      "Last 30 days",
      "This year",
      "Last year",
    ]);
    const nov = lastMonth(b);
    expect(nov.label).toBe("Nov 1 – Nov 30, 2026");
    const view = report(b, nov);
    expect(view.empty).toBe(false);
    expect(view.chart.bars).toHaveLength(30);
    expect(view.chart.title).toBe("Hours per day");
    expect(view.groups.reduce((n, g) => n + parseInt(g.sub, 10), 0)).toBe(view.entry_count);
    expect(view.detail.rows).toHaveLength(Math.min(50, view.entry_count));
    expect(view.kpis.required_note.text).toBe("145h · default");
    expect(view.weekly.columns[0]).toBe("Nov 1");
    expect(view.weekly.columns).toHaveLength(6);
    expect(view.weekly.total).toBe(view.total_hours);
  });

  it("shifts, filters and previews the Reports period", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const nov = lastMonth(b);
    expect((b.handle("shift_period", { period: nov, direction: -1 }) as PeriodView).label).toBe(
      "Oct 1 – Oct 31, 2026",
    );
    expect((b.handle("shift_period", { period: nov, direction: 1 }) as PeriodView).label).toBe(
      "Dec 1 – Dec 31, 2026",
    );
    const week = { start: "2026-11-30", end: "2026-12-06", label: "" };
    expect((b.handle("shift_period", { period: week, direction: 1 }) as PeriodView).start).toBe(
      "2026-12-07",
    );
    const one = report(b, nov, { filter: { ...EMPTY_FILTER, project_id: 1 } });
    expect(one.groups.every((g) => g.name === "Platform API")).toBe(true);
    expect(one.kpis.required.hours).toBe("145");
    expect((b.handle("salary_preview", { period: nov }) as SalaryPreview).period_label).toBe(
      "Nov 1 – Nov 30, 2026",
    );
    const oct = { start: "2026-10-01", end: "2026-10-31", label: "" };
    expect((b.handle("salary_preview", { period: oct }) as SalaryPreview).period_label).toBe(
      "Oct 1 – Oct 31, 2026",
    );
    expect((b.handle("salary_preview", {}) as SalaryPreview).period_label).toBe(
      "Nov 1 – Nov 30, 2026",
    );
  });

  it("labels periods across years and refuses a bad one", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const winter = { start: "2026-12-01", end: "2027-01-31", label: "" };
    expect((b.handle("shift_period", { period: winter, direction: 0 }) as PeriodView).label).toBe(
      "Dec 1, 2026 – Jan 31, 2027",
    );
    const backwards = { start: "2026-12-02", end: "2026-12-01", label: "" };
    expect(() => b.handle("shift_period", { period: backwards, direction: 1 })).toThrow(
      expect.objectContaining({ message: "Pick a valid period" }),
    );
  });

  it("settles a long period once, with monthly chart buckets", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const year = { start: "2026-01-01", end: "2026-12-31", label: "" };
    const view = report(b, year);
    expect(view.chart.title).toBe("Hours per month");
    expect(view.chart.bars).toHaveLength(12);
    expect(view.kpis.required_note.text).toBe("145 h a month, spread over working days");
    expect(view.kpis.required.hours).toBe("1,740");
  });

  it("answers a period with no required time without dividing by zero", () => {
    const b = new MockBackend(() => FIXED_NOW);
    b.handle("set_month_override", { year_month: "2026-11", hours: "0" });
    const view = report(b, lastMonth(b));
    expect(view.kpis.required.hours).toBe("0");
    expect(view.kpis.worked_note).toBe(`${view.entry_count} entries`);
    expect(view.kpis.progress_percent).toBe(0);
    expect(view.kpis.difference_label).toBe("Extra hours");
  });

  it("keeps the active filter's archived project in the picker", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const input = { ...projectInput, name: "Old", estimate_hours: "0" };
    const added = b.handle("add_project", { input }) as { id: number };
    b.handle("set_project_archived", { id: added.id, archived: true });
    const nov = lastMonth(b);
    expect(report(b, nov).options.projects.some((p) => p.id === added.id)).toBe(false);
    const active = report(b, nov, { filter: { ...EMPTY_FILTER, project_id: added.id } });
    expect(active.empty).toBe(true);
    expect(active.options.projects.find((p) => p.id === added.id)?.hours).toBe("");
  });

  it("writes the mock CSV's data rows from the report groups", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const csv = b.handle("export_preview", { request: ExportFixture.request() }) as ExportPreview;
    const [, first, second] = csv.text!.split("\n");
    expect(first).toBe("Platform API,27,67:40,67.67,45.7%");
    expect(second).toBe("Dashboard UI,14,34:00,34.00,23.0%");
  });

  it("previews and saves exports", () => {
    const b = new MockBackend(() => FIXED_NOW);
    const request = ExportFixture.request();
    const csv = b.handle("export_preview", { request }) as ExportPreview;
    expect(csv.file_name).toBe("tallyhour-summary-2026-11-01_2026-11-30.csv");
    expect(csv.text!.startsWith("Project,Entries,Hours,Decimal hours,Share\n")).toBe(true);
    expect(csv.locked).toBe("groups");
    const pdf = b.handle("export_preview", {
      request: { ...request, format: "pdf", kind: "salary" },
    }) as ExportPreview;
    expect(pdf.page!.title).toBe("Salary statement");
    expect(pdf.page!.tables.map((table) => table.title)).toEqual(["Hours", "Pay", null]);
    expect(pdf.page!.signature).toEqual(["Employee signature", "Manager approval"]);
    expect(pdf.page!.manager_line).toBe("");
    const [required, worked] = pdf.page!.tables[0].rows.map((row) => row.cells[1]);
    expect([required, worked]).toEqual([
      expect.stringMatching(/^\d+h \d{2}m$/),
      expect.stringMatching(/^\d+h \d{2}m$/),
    ]);
    expect((b.handle("export_file", { request }) as ExportSaved).file_name).toBe(csv.file_name);
    expect((b.handle("export_file", { request }) as ExportSaved).path).toBe(
      `~/Downloads/${csv.file_name}`,
    );
  });

  describe("idle", () => {
    it("resolves a sampled idle period like the Rust service", () => {
      let now = NOW;
      const mock = new MockBackend(() => now);
      const running = mock.handle("get_running", {}) as EntryView;
      const first = mock.idleSample()!;
      expect(first.away_label).toBe("12 min");
      expect([first.entry_id, first.entry_start_ms]).toEqual([running.id, running.start_utc_ms]);
      const kept = mock.handle("resolve_idle", {
        prompt_id: first.prompt_id,
        choice: "trim",
      }) as EntryView;
      expect(kept.start_utc_ms).toBe(running.start_utc_ms + 12 * 60_000);
      expect(() =>
        mock.handle("resolve_idle", { prompt_id: first.prompt_id, choice: "keep" }),
      ).toThrow();
      const second = mock.idleSample()!;
      expect(second.prompt_id).toBeGreaterThan(first.prompt_id);
      now += 1_000;
      const stopped = mock.handle("resolve_idle", {
        prompt_id: second.prompt_id,
        choice: "stop",
      }) as EntryView;
      expect(stopped.end_utc_ms).toBe(NOW - 12 * 60_000);
      expect(mock.handle("get_running", {})).toBeNull();
    });

    it("keeps the sampled prompt pending until it is answered, and holds one at a time", () => {
      const b = backend();
      const prompt = b.idleSample()!;
      expect(b.handle("pending_idle", {})).toEqual(prompt);
      expect(b.idleSample()).toBeNull(); // one waits already
      b.handle("resolve_idle", { prompt_id: prompt.prompt_id, choice: "keep" });
      expect(b.handle("pending_idle", {})).toBeNull();
    });

    it("refuses an answer to an earlier prompt and keeps the new one", () => {
      const b = backend();
      const before = b.handle("get_running", {}) as EntryView;
      const first = b.idleSample()!;
      b.handle("resolve_idle", { prompt_id: first.prompt_id, choice: "keep" });
      const second = b.idleSample()!;
      expect(() =>
        b.handle("resolve_idle", { prompt_id: first.prompt_id, choice: "trim" }),
      ).toThrow(expect.objectContaining({ code: "invalid_input", message: MOCK_IDLE_STALE }));
      expect(b.handle("get_running", {})).toEqual(before);
      expect(b.handle("pending_idle", {})).toEqual(second);
    });

    it("refuses a stale answer when another entry runs (R9) and clears the sample", () => {
      const b = backend();
      const prompt = b.idleSample()!;
      b.handle("start_timer", { fields });
      expect(() =>
        b.handle("resolve_idle", { prompt_id: prompt.prompt_id, choice: "trim" }),
      ).toThrow(expect.objectContaining({ code: "invalid_input", message: MOCK_IDLE_STALE }));
      expect(b.handle("pending_idle", {})).toBeNull();
      expect((b.handle("get_running", {}) as EntryView).start_utc_ms).toBe(NOW);
    });

    it("pending_idle drops a waiting prompt whose entry no longer runs", () => {
      const b = backend();
      b.idleSample();
      b.handle("stop_timer", {});
      expect(b.handle("pending_idle", {})).toBeNull();
      b.handle("start_timer", { fields });
      expect(b.handle("pending_idle", {})).toBeNull(); // not revived for the new entry
    });

    it("drops a waiting prompt about an entry that no longer runs before sampling again", () => {
      const b = backend();
      b.idleSample();
      b.handle("start_timer", { fields });
      const fresh = b.idleSample()!;
      expect(fresh.entry_start_ms).toBe(NOW);
    });

    it("discards the entry when less than 30 s of work precede the away period (row 8)", () => {
      let now = NOW;
      const b = new MockBackend(() => now);
      b.handle("start_timer", { fields });
      now = NOW + 12 * 60_000 + 10_000;
      const prompt = b.idleSample()!;
      expect(prompt).not.toBeNull();
      expect(b.handle("resolve_idle", { prompt_id: prompt.prompt_id, choice: "stop" })).toBeNull();
      expect(b.handle("get_running", {})).toBeNull();
    });

    it("never moves the start past now when trimming", () => {
      let now = NOW;
      const b = new MockBackend(() => now);
      b.handle("start_timer", { fields });
      now = NOW + 60_000;
      const prompt = b.idleSample()!;
      const trimmed = b.handle("resolve_idle", {
        prompt_id: prompt.prompt_id,
        choice: "trim",
      }) as EntryView;
      expect(trimmed.start_utc_ms).toBe(now);
    });

    it("samples nothing without a running timer", () => {
      const b = backend();
      b.handle("stop_timer", {});
      expect(b.idleSample()).toBeNull();
      expect(b.handle("pending_idle", {})).toBeNull();
    });
  });

  it("imports the sample once after the order is picked", () => {
    const b = backend();
    const count = () =>
      (b.handle("list_recent", { days: 14 }) as RecentEntries).days.flatMap((d) => d.entries)
        .length;
    const before = count();
    const asking = b.handle("import_clockify_pick", {}) as ImportPreview;
    expect(asking.date_order).toBeNull();
    expect(asking.file_name).toBe("clockify-detailed-report.csv");
    expect(() => b.handle("import_clockify_commit", { date_order: null })).toThrow();
    const ready = b.handle("import_clockify_preview", {
      date_order: "day_first",
    }) as ImportPreview;
    expect(ready.can_import).toBe(true);
    expect(ready.import_label).toBe("Import 3 entries");
    expect(ready.figures.map((f) => f.label)).toEqual([
      "Format",
      "Rows in the file",
      "Dates",
      "New entries",
      "Already in Tallyhour",
      "Skipped",
      "New projects",
      "New tags",
    ]);
    expect(ready.figures[0].value).toBe("DD/MM/YYYY · 12-hour");
    const done = b.handle("import_clockify_commit", {
      date_order: "day_first",
    }) as ImportDone;
    expect(done.entries).toBe(3);
    expect(done.message).toBe("Imported 3 entries from Clockify · 1 new project · 1 new tag");
    expect(count()).toBe(before + 3);
    const again = b.handle("import_clockify_preview", {
      date_order: "day_first",
    }) as ImportPreview;
    expect(again.import_label).toBe("Nothing new to import");
    expect(again.can_import).toBe(false);
    expect(again.figures.find((f) => f.label === "Already in Tallyhour")?.value).toBe("3");
    expect(() => b.handle("import_clockify_commit", { date_order: "day_first" })).toThrow();
    expect(b.handle("import_clockify_cancel", {})).toBeNull();
  });

  it("saves a backup and previews a restore from the current data", () => {
    const b = backend();
    expect(b.handle("backup_save", {})).toEqual({
      file_name: "tallyhour-backup-2026-12-11.json",
      path: "~/Downloads/tallyhour-backup-2026-12-11.json",
    });
    const preview = b.handle("restore_pick", {}) as RestorePreview;
    expect(preview.figures.map((f) => f.label)).toEqual([
      "Backup made",
      "Entries",
      "Projects",
      "Tags",
      "Months with different hours",
      "Dates",
      "Running timer",
    ]);
    expect(preview.figures[0].value).toBe("Dec 11, 2026 10:24");
    expect(preview.figures.at(-1)?.value).toBe("Yes");
    expect(preview.warning).toMatch(
      /^Restoring replaces all data in Tallyhour, including [\d,]+ entries now\. The current database is copied next to it first\.$/,
    );
    const done = b.handle("restore_confirm", {}) as RestoreDone;
    expect(done.safety_copy).toBe("tallyhour-before-restore-2026-12-11_102400.db");
    expect(done.message).toBe(
      "Backup restored. The old data was saved as tallyhour-before-restore-2026-12-11_102400.db",
    );
    expect(b.handle("restore_cancel", {})).toBeNull();
  });
});
