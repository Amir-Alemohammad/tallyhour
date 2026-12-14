import { FakeProjectsApi } from "../stores/__tests__/support/FakeProjectsApi";
import { FakeReportsApi } from "../stores/__tests__/support/FakeReportsApi";
import { FakeSettingsApi } from "../stores/__tests__/support/FakeSettingsApi";
import { FakeTagsApi } from "../stores/__tests__/support/FakeTagsApi";
import { FakeTrackerApi } from "../stores/__tests__/support/FakeTrackerApi";
import { CalendarFixture } from "./CalendarFixture";
import { DataFixture } from "./DataFixture";
import { ExportFixture } from "./ExportFixture";
import { ReportFixture } from "./ReportFixture";
import { ZoneFixture } from "./ZoneFixture";

/** Replies to every command App sends at start-up and on the Projects, Reports and Settings screens. */
export class AppReplies {
  /** The reply to `command`, or `null` for a command with nothing to return. */
  static to(command: string): unknown {
    return AppReplies.all()[command] ?? null;
  }

  private static all(): Record<string, unknown> {
    return {
      get_theme: "system",
      get_time_zone: ZoneFixture.systemView(),
      list_time_zones: ZoneFixture.options(),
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
  }
}
