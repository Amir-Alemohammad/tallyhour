import { describe, expect, it } from "vitest";
import { COMMANDS } from "../../constants/commands";
import type { EntryView } from "../../types/generated/EntryView";
import type { ProjectsPage } from "../../types/generated/ProjectsPage";
import type { RecentEntries } from "../../types/generated/RecentEntries";
import type { SalaryPreview } from "../../types/generated/SalaryPreview";
import type { SettingsForm } from "../../types/generated/SettingsForm";
import type { SettingsSaveResult } from "../../types/generated/SettingsSaveResult";
import type { TagRowView } from "../../types/generated/TagRowView";
import { MockBackend } from "../MockBackend";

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
};

const MAX_SEED_ENTRY_ID = 500;

/** Only November 2026 entries: 15 days of 10:03, so 150:45 worked ("now" is Dec 11). */
function pricedBackend(): MockBackend {
  const b = backend();
  // A fresh backend numbers its seed entries 1..n, so this clears every one (running included).
  for (let id = 1; id <= MAX_SEED_ENTRY_ID; id++) {
    try {
      b.handle("delete_entry", { id });
    } catch (failure) {
      expect(failure).toHaveProperty("code", "not_found");
    }
  }
  expect((b.handle("list_recent", { days: 3660 }) as RecentEntries).days).toEqual([]);
  expect(b.handle("get_running", {})).toBeNull();
  for (let day = 2; day <= 16; day++) {
    const date = `2026-11-${String(day).padStart(2, "0")}`;
    b.handle("create_entry", { fields, span: { date, from: "09:00", to: "19:03" } });
  }
  return b;
}

const settingsForm = (b: MockBackend) => b.handle("get_settings", {}) as SettingsForm;

describe("MockBackend", () => {
  it("serves the tracker commands consistently", () => {
    const b = new MockBackend(() => new Date(2026, 11, 11, 10, 24).getTime());
    expect((b.handle("get_running", {}) as EntryView).description).toBe(
      "Export spec for salary report",
    );
    const stopped = b.handle("stop_timer", {}) as EntryView;
    expect(stopped.duration_label).toBe("1:24");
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
});
