import { emit } from "@tauri-apps/api/event";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { cleanup, render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FakeIdleApi } from "../stores/__tests__/support/FakeIdleApi";
import { FakeMedia } from "../stores/__tests__/support/FakeMedia";
import { FakeProjectsApi } from "../stores/__tests__/support/FakeProjectsApi";
import { FakeReportsApi } from "../stores/__tests__/support/FakeReportsApi";
import { FakeSettingsApi } from "../stores/__tests__/support/FakeSettingsApi";
import { FakeTagsApi } from "../stores/__tests__/support/FakeTagsApi";
import { FakeTrackerApi } from "../stores/__tests__/support/FakeTrackerApi";
import { CalendarFixture } from "../test/CalendarFixture";
import { DataFixture } from "../test/DataFixture";
import { ExportFixture } from "../test/ExportFixture";
import { ReportFixture } from "../test/ReportFixture";
import { user } from "../test/user";
import App from "../App.svelte";

/** Replies to every command App sends at start-up and on the Projects, Reports and Settings screens. */
function reply(command: string): unknown {
  const replies: Record<string, unknown> = {
    get_theme: "system",
    list_projects: [],
    list_tags: [],
    get_running: null,
    pending_idle: null,
    resolve_idle: FakeTrackerApi.view(),
    list_recent: { days: [], day_count: 0, has_more: false },
    week_total: { minutes: 0 },
    get_projects_page: FakeProjectsApi.page(),
    set_project_archived: { ...FakeProjectsApi.row(), archived: true },
    delete_tag: true,
    list_tag_rows: [FakeTagsApi.row({ id: 1, name: "backend" })],
    report_presets: FakeReportsApi.presetViews(),
    get_report: ReportFixture.view(),
    export_preview: ExportFixture.preview(),
    delete_entry: FakeTrackerApi.view({ id: 2 }),
    list_month_overrides: [],
    set_month_override: [{ year_month: "2026-11", hours: 150 }],
    get_settings: FakeSettingsApi.form(),
    salary_preview: FakeSettingsApi.preview(),
    calendar_week: CalendarFixture.week(),
    create_entry: FakeTrackerApi.view(),
    get_database_path: "/data/tallyhour.db",
    import_clockify_pick: DataFixture.importPreview(),
    import_clockify_commit: DataFixture.importDone(),
    restore_pick: DataFixture.restorePreview(),
    restore_confirm: DataFixture.restoreDone(),
  };
  return replies[command] ?? null;
}

describe("App", () => {
  let commands: string[];
  let payloads: Record<string, unknown>[];
  let quitFails: boolean;
  let resolveFails: boolean;

  beforeEach(() => {
    vi.stubGlobal("matchMedia", () => new FakeMedia(false));
    commands = [];
    payloads = [];
    quitFails = false;
    resolveFails = false;
    mockIPC(
      (command, payload) => {
        commands.push(command);
        payloads.push((payload ?? {}) as Record<string, unknown>);
        if (command === "quit_app" && quitFails) {
          return Promise.reject({ code: "invalid_input", message: "Cannot quit" });
        }
        if (command === "resolve_idle" && resolveFails) {
          return Promise.reject({ code: "database", message: "disk I/O error" });
        }
        if (command === "pending_idle" && resolveFails) return FakeIdleApi.prompt();
        if (command === "calendar_week") return CalendarFixture.weekFor(payload);
        return reply(command);
      },
      { shouldMockEvents: true },
    );
  });
  afterEach(async () => {
    cleanup();
    // App's cleanup unlistens asynchronously, and needs the event mock until it has finished.
    await new Promise((resolve) => setTimeout(resolve, 0));
    clearMocks();
    vi.unstubAllGlobals();
  });

  async function openProjects() {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Projects" }));
    await view.findByRole("rowheader", { name: /Platform API/ });
    return view;
  }

  function countOf(command: string): number {
    return commands.filter((name) => name === command).length;
  }

  function lastPayload(command: string): Record<string, unknown> | undefined {
    return payloads[commands.lastIndexOf(command)];
  }

  async function openReports() {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Reports" }));
    await view.findByText("Hours per day");
    return view;
  }

  it("a project change reloads the catalog and the tracker", async () => {
    const { getAllByRole } = await openProjects();
    const before = { catalog: countOf("list_projects"), tracker: countOf("list_recent") };
    await user.click(getAllByRole("button", { name: "Archive" })[0]);
    await vi.waitFor(() => expect(countOf("list_projects")).toBe(before.catalog + 1));
    expect(countOf("list_recent")).toBe(before.tracker + 1);
  });

  it("a tag deletion reloads the catalog and the tracker", async () => {
    const { getByRole } = await openProjects();
    await user.click(getByRole("button", { name: "Tags" }));
    const before = { catalog: countOf("list_tags"), tracker: countOf("list_recent") };
    await user.click(await vi.waitFor(() => getByRole("button", { name: "Delete tag backend" })));
    await vi.waitFor(() => expect(countOf("list_tags")).toBe(before.catalog + 1));
    expect(countOf("list_recent")).toBe(before.tracker + 1);
  });

  it("Export on Reports opens the export dialog and asks for a preview", async () => {
    const { getByRole, findByRole } = await openReports();
    await user.click(getByRole("button", { name: "Export" }));
    expect(await findByRole("dialog", { name: "Export report" })).toBeInTheDocument();
    await vi.waitFor(() => expect(countOf("export_preview")).toBe(1));
  });

  it("an entry deleted on Reports reloads the report", async () => {
    const { getByRole, getAllByRole } = await openReports();
    await user.click(getByRole("button", { name: "Detailed" }));
    const before = countOf("get_report");
    await user.click(getAllByRole("button", { name: "Delete entry" })[1]);
    await vi.waitFor(() => expect(countOf("get_report")).toBe(before + 1));
  });

  it("a month override change reloads the report and the salary preview", async () => {
    const { getByRole, getByLabelText } = await openReports();
    const before = { report: countOf("get_report"), preview: countOf("salary_preview") };
    await user.click(getByRole("button", { name: "Edit required hours for Nov 2026" }));
    await user.clear(getByLabelText("Required hours for Nov 2026"));
    await user.type(getByLabelText("Required hours for Nov 2026"), "150");
    await user.click(getByRole("button", { name: "Save" }));
    await vi.waitFor(() => expect(countOf("get_report")).toBe(before.report + 1));
    expect(countOf("salary_preview")).toBe(before.preview + 1);
  });

  it("the Settings preview uses the period picked in Reports", async () => {
    const { getByRole } = await openReports();
    await user.click(getByRole("button", { name: "Settings" }));
    await vi.waitFor(() => expect(countOf("salary_preview")).toBeGreaterThan(0));
    expect(lastPayload("salary_preview")).toEqual({
      period: { start: "2026-11-01", end: "2026-11-30" },
    });
  });

  it("opens Calendar, adds time from an empty hour and reloads the week", async () => {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Calendar" }));
    await user.click(await view.findByRole("button", { name: "Add time on Tue, Dec 8 at 09:00" }));
    await user.click(view.getByRole("button", { name: "Save" }));
    await vi.waitFor(() => expect(view.queryByRole("dialog")).toBeNull());
    expect(countOf("calendar_week")).toBe(2);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(countOf("calendar_week")).toBe(2);
    expect(payloads[commands.lastIndexOf("create_entry")]).toMatchObject({
      span: { date: "2026-12-08", from: "09:00", to: "10:00" },
    });
  });

  it("keeps the previous week after a trip to the tracker", async () => {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Calendar" }));
    await user.click(await view.findByRole("button", { name: "Previous week" }));
    await view.findByRole("button", { name: "Nov 30 – Dec 6, 2026" });
    await user.click(view.getByRole("button", { name: "Time tracker" }));
    await user.click(view.getByRole("button", { name: "Calendar" }));
    expect(await view.findByRole("button", { name: "Nov 30 – Dec 6, 2026" })).toBeInTheDocument();
    expect(lastPayload("calendar_week")).toEqual({ offset: -1 });
  });

  it("the running block takes you to the tracker", async () => {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Calendar" }));
    await user.click(await view.findByRole("button", { name: /running/ }));
    expect(await view.findByRole("heading", { name: "Time tracker" })).toBeInTheDocument();
  });

  it("an idle-prompt event opens the dialog and Keep resolves it", async () => {
    const view = render(App);
    await vi.waitFor(async () => {
      await emit("idle-prompt", FakeIdleApi.prompt());
      expect(view.getByRole("dialog", { name: "You were away" })).toBeInTheDocument();
    });
    await user.click(view.getByRole("button", { name: "Keep the time" }));
    expect(payloads[commands.lastIndexOf("resolve_idle")]).toEqual({
      prompt_id: 1,
      choice: "keep",
    });
  });

  it("an idle answer that fails shows the prompt again", async () => {
    vi.spyOn(console, "error").mockImplementation(() => {});
    const view = render(App);
    await vi.waitFor(async () => {
      await emit("idle-prompt", FakeIdleApi.prompt());
      expect(view.getByRole("dialog", { name: "You were away" })).toBeInTheDocument();
    });
    resolveFails = true;
    await user.click(view.getByRole("button", { name: "Remove the idle time and keep going" }));
    await vi.waitFor(() => expect(countOf("pending_idle")).toBeGreaterThanOrEqual(2));
    expect(await view.findByRole("dialog", { name: "You were away" })).toBeInTheDocument();
  });

  it("a timer-changed event reloads the running timer", async () => {
    render(App);
    await vi.waitFor(() => expect(countOf("get_running")).toBe(1));
    await vi.waitFor(async () => {
      await emit("timer-changed", null);
      expect(countOf("get_running")).toBeGreaterThanOrEqual(2);
    });
  });

  it("Cmd+Q quits", async () => {
    render(App);
    await user.keyboard("{Meta>}q{/Meta}");
    await vi.waitFor(() => expect(commands).toContain("quit_app"));
  });

  it("quits from a non-Latin layout, where the key is not q", async () => {
    render(App);
    window.dispatchEvent(
      new KeyboardEvent("keydown", { key: "ض", code: "KeyQ", ctrlKey: true, cancelable: true }),
    );
    await vi.waitFor(() => expect(commands).toContain("quit_app"));
  });

  it("Ctrl+Shift+Q does not quit and is not prevented", async () => {
    render(App);
    const event = new KeyboardEvent("keydown", {
      key: "Q",
      code: "KeyQ",
      ctrlKey: true,
      shiftKey: true,
      cancelable: true,
    });
    window.dispatchEvent(event);
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(event.defaultPrevented).toBe(false);
    expect(commands).not.toContain("quit_app");
  });

  it("Enter in the description sends the typed text", async () => {
    const view = render(App);
    await user.type(view.getByLabelText("What are you working on?"), "Write tests{Enter}");
    await vi.waitFor(() => expect(commands).toContain("start_timer"));
    expect(lastPayload("start_timer")).toMatchObject({
      fields: { description: "Write tests" },
    });
  });

  it("a failed quit is toasted", async () => {
    quitFails = true;
    const view = render(App);
    await user.keyboard("{Control>}q{/Control}");
    expect(await view.findByText("Cannot quit")).toBeInTheDocument();
  });

  it("Ctrl+Q quits", async () => {
    render(App);
    await user.keyboard("{Control>}q{/Control}");
    await vi.waitFor(() => expect(commands).toContain("quit_app"));
  });

  it("Settings previews the idle prompt without calling the backend", async () => {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Settings" }));
    await user.click(await view.findByRole("button", { name: "Preview the idle prompt" }));
    const dialog = await view.findByRole("dialog", { name: "You were away" });
    expect(dialog).toHaveTextContent("while the timer was running on your last project");
    await user.click(view.getByRole("button", { name: "Remove it and stop the timer" }));
    expect(view.queryByRole("dialog")).toBeNull();
    expect(commands).not.toContain("resolve_idle");
  });

  it("an import reloads the tracker and the catalog", async () => {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Settings" }));
    const importButton = await view.findByRole("button", { name: "Import from Clockify (CSV)…" });
    const before = {
      running: countOf("get_running"),
      projects: countOf("list_projects"),
      preview: countOf("salary_preview"),
    };
    await user.click(importButton);
    await user.click(await view.findByRole("button", { name: "Import 2 entries" }));
    await vi.waitFor(() => expect(countOf("get_running")).toBe(before.running + 1));
    expect(countOf("list_projects")).toBe(before.projects + 1);
    await vi.waitFor(() => expect(countOf("salary_preview")).toBe(before.preview + 1));
  });

  it("a restore reloads settings and theme, and leaves the tracker to timer-changed", async () => {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Settings" }));
    const restoreButton = await view.findByRole("button", {
      name: "Restore from backup (JSON)…",
    });
    const before = {
      settings: countOf("get_settings"),
      theme: countOf("get_theme"),
      running: countOf("get_running"),
      preview: countOf("salary_preview"),
    };
    await user.click(restoreButton);
    await user.click(await view.findByRole("button", { name: "Replace all data" }));
    await vi.waitFor(() => expect(countOf("get_settings")).toBe(before.settings + 1));
    expect(countOf("get_theme")).toBe(before.theme + 1);
    await vi.waitFor(() => expect(countOf("salary_preview")).toBe(before.preview + 1));
    expect(countOf("get_running")).toBe(before.running);
  });
});
