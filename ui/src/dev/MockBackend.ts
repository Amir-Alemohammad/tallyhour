import { COMMANDS } from "../constants/commands";
import type { DateOrder } from "../types/generated/DateOrder";
import type { ExportRequest } from "../types/generated/ExportRequest";
import type { IdleChoice } from "../types/generated/IdleChoice";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import type { EntryFields } from "../types/generated/EntryFields";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { ProjectInput } from "../types/generated/ProjectInput";
import type { ReportQuery } from "../types/generated/ReportQuery";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { SpanInput } from "../types/generated/SpanInput";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { MockBackendOptions } from "../types/mock";
import { MockCalendarWeek } from "./MockCalendarWeek";
import { MockCatalog } from "./MockCatalog";
import { MockData } from "./MockData";
import { MockDb } from "./MockDb";
import { MockEntries } from "./MockEntries";
import { MockExport } from "./MockExport";
import { MockIdle } from "./MockIdle";
import { MockMoney } from "./MockMoney";
import { MockOverrides } from "./MockOverrides";
import { MockPay } from "./MockPay";
import { MockPeriods } from "./MockPeriods";
import { MockReport } from "./MockReport";
import { MockReportRows } from "./MockReportRows";
import { MockReportSections } from "./MockReportSections";
import { MockRequired } from "./MockRequired";
import { MockRestore } from "./MockRestore";
import { MockProjects } from "./MockProjects";
import { MockSettings } from "./MockSettings";
import { MockTags } from "./MockTags";
import { MockTimer } from "./MockTimer";
import { MockViews } from "./MockViews";
import { MockZone } from "./MockZone";

type Args = Record<string, unknown>;
type Handler = (args: Args) => unknown;

/**
 * Dev-only, in-memory stand-in for the Tauri commands, for checking the UI in a browser
 * (`pnpm vite:mock`). It is a sanctioned duplicate of the Rust services (ruling F12):
 * Rust stays the authority, and this is never bundled in a production build.
 */
export class MockBackend {
  private readonly handlers: Record<string, Handler>;
  private readonly idle: MockIdle;

  constructor(now: () => number, options: MockBackendOptions = {}) {
    const db = new MockDb(now());
    if (options.emptyEntries) db.clearEntries();
    const views = new MockViews(
      () => db.projects,
      () => db.tags,
    );
    const timer = new MockTimer(db, views, now);
    this.idle = new MockIdle(db, views, timer, now);
    const entries = new MockEntries(db, views, now);
    const catalog = new MockCatalog(db);
    const projects = new MockProjects(db, now);
    const tags = new MockTags(db);
    const settings = new MockSettings(db);
    const overrides = new MockOverrides(db);
    const periods = new MockPeriods(now);
    const rows = new MockReportRows(db);
    const required = new MockRequired(db);
    const money = new MockMoney(db);
    const pay = new MockPay(db, periods, rows, required, money);
    const sections = new MockReportSections(money);
    const report = new MockReport(db, views, pay, required, rows, sections, money);
    const exports = new MockExport(db, report);
    const calendar = new MockCalendarWeek(db, views, now);
    const data = new MockData(db, catalog, now);
    const restore = new MockRestore(db, now);
    const zone = new MockZone();
    this.handlers = {
      [COMMANDS.getRunning]: () => timer.running(),
      [COMMANDS.startTimer]: (a) => timer.start(a.fields as EntryFields),
      [COMMANDS.stopTimer]: () => timer.stop(),
      [COMMANDS.discardTimer]: () => timer.discard(),
      [COMMANDS.updateRunning]: (a) => timer.updateRunning(a.fields as EntryFields),
      [COMMANDS.continueEntry]: (a) => timer.continueEntry(a.id as number),
      [COMMANDS.createEntry]: (a) => entries.create(a.fields as EntryFields, a.span as SpanInput),
      [COMMANDS.updateEntry]: (a) =>
        entries.update(
          a.id as number,
          a.fields as EntryFields,
          (a.span ?? null) as SpanInput | null,
        ),
      [COMMANDS.deleteEntry]: (a) => entries.delete(a.id as number),
      [COMMANDS.restoreEntry]: (a) =>
        entries.restore(a.fields as EntryFields, a.start_utc_ms as number, a.end_utc_ms as number),
      [COMMANDS.listRecent]: (a) => entries.recent(a.days as number),
      [COMMANDS.weekTotal]: () => entries.weekTotal(),
      [COMMANDS.listProjects]: (a) => catalog.projects(Boolean(a.include_archived)),
      [COMMANDS.listTags]: () => catalog.tags(),
      [COMMANDS.createProject]: (a) => catalog.createProject(a.name as string),
      [COMMANDS.createTag]: (a) => catalog.createTag(a.name as string),
      [COMMANDS.getTheme]: () => catalog.theme(),
      [COMMANDS.setTheme]: (a) => catalog.setTheme(a.theme as ThemeChoice),
      [COMMANDS.getTimeZone]: () => zone.view(),
      [COMMANDS.listTimeZones]: () => zone.options(),
      [COMMANDS.setTimeZone]: (a) => zone.set((a.choice ?? null) as string | null),
      [COMMANDS.getProjectsPage]: (a) => projects.page(Boolean(a.include_archived)),
      [COMMANDS.addProject]: (a) => projects.add(a.input as ProjectInput),
      [COMMANDS.editProject]: (a) => projects.edit(a.id as number, a.input as ProjectInput),
      [COMMANDS.setProjectArchived]: (a) =>
        projects.setArchived(a.id as number, Boolean(a.archived)),
      [COMMANDS.deleteProject]: (a) => projects.remove(a.id as number),
      [COMMANDS.listTagRows]: () => tags.rows(),
      [COMMANDS.deleteTag]: (a) => tags.remove(a.id as number),
      [COMMANDS.getSettings]: () => settings.form(),
      [COMMANDS.saveSettings]: (a) => settings.save(a.form as SettingsForm),
      [COMMANDS.getDatabasePath]: () => settings.databasePath(),
      [COMMANDS.listMonthOverrides]: () => overrides.list(),
      [COMMANDS.setMonthOverride]: (a) => overrides.set(a.year_month as string, a.hours as string),
      [COMMANDS.removeMonthOverride]: (a) => overrides.remove(a.year_month as string),
      [COMMANDS.salaryPreview]: (a) => pay.preview((a.period ?? null) as PeriodInput | null),
      [COMMANDS.getReport]: (a) => report.view(a.query as ReportQuery),
      [COMMANDS.reportPresets]: () => periods.presets(),
      [COMMANDS.exportPreview]: (a) => exports.preview(a.request as ExportRequest),
      [COMMANDS.exportFile]: (a) => exports.save(a.request as ExportRequest),
      [COMMANDS.calendarWeek]: (a) => calendar.week(a.offset as number),
      [COMMANDS.shiftPeriod]: (a) => periods.shift(a.period as PeriodInput, a.direction as number),
      [COMMANDS.pendingIdle]: () => this.idle.pending(),
      [COMMANDS.resolveIdle]: (a) =>
        this.idle.resolve(a.prompt_id as number, a.choice as IdleChoice),
      [COMMANDS.importClockifyPick]: () => data.pickImport(),
      [COMMANDS.importClockifyPreview]: (a) => data.previewImport(a.date_order as DateOrder),
      [COMMANDS.importClockifyCommit]: (a) =>
        data.commitImport((a.date_order ?? null) as DateOrder | null),
      [COMMANDS.importClockifyCancel]: () => data.cancelImport(),
      [COMMANDS.backupSave]: () => data.saveBackup(),
      [COMMANDS.restorePick]: () => restore.pick(),
      [COMMANDS.restoreConfirm]: () => restore.confirm(),
      [COMMANDS.restoreCancel]: () => restore.cancel(),
      [COMMANDS.quitApp]: () => null,
    };
  }

  /** A sampled idle prompt for the running entry, for the dev hook. */
  idleSample(): IdlePromptView | null {
    return this.idle.sample();
  }

  handle(cmd: string, args: Args): unknown {
    const handler = this.handlers[cmd];
    if (!handler) throw new Error(`MockBackend: unknown command ${cmd}`);
    return handler(args ?? {});
  }
}
