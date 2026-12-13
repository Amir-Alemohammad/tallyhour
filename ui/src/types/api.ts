import type { COMMANDS } from "../constants/commands";
import type { EVENTS } from "../constants/events";
import type { CalendarWeekView } from "./generated/CalendarWeekView";
import type { EntryFields } from "./generated/EntryFields";
import type { EntryView } from "./generated/EntryView";
import type { DateOrder } from "./generated/DateOrder";
import type { ExportPreview } from "./generated/ExportPreview";
import type { ExportRequest } from "./generated/ExportRequest";
import type { ExportSaved } from "./generated/ExportSaved";
import type { ImportDone } from "./generated/ImportDone";
import type { ImportPreview } from "./generated/ImportPreview";
import type { RestoreDone } from "./generated/RestoreDone";
import type { RestorePreview } from "./generated/RestorePreview";
import type { IdleChoice } from "./generated/IdleChoice";
import type { IdlePromptView } from "./generated/IdlePromptView";
import type { MonthOverrideView } from "./generated/MonthOverrideView";
import type { PeriodInput } from "./generated/PeriodInput";
import type { PeriodView } from "./generated/PeriodView";
import type { PresetView } from "./generated/PresetView";
import type { ProjectInput } from "./generated/ProjectInput";
import type { ProjectsPage } from "./generated/ProjectsPage";
import type { ProjectView } from "./generated/ProjectView";
import type { RecentEntries } from "./generated/RecentEntries";
import type { ReportQuery } from "./generated/ReportQuery";
import type { ReportView } from "./generated/ReportView";
import type { SalaryPreview } from "./generated/SalaryPreview";
import type { SettingsForm } from "./generated/SettingsForm";
import type { SettingsSaveResult } from "./generated/SettingsSaveResult";
import type { SpanInput } from "./generated/SpanInput";
import type { TagRowView } from "./generated/TagRowView";
import type { TagView } from "./generated/TagView";
import type { ThemeChoice } from "./generated/ThemeChoice";
import type { WeekTotal } from "./generated/WeekTotal";

export type CommandName = (typeof COMMANDS)[keyof typeof COMMANDS];

export type EventName = (typeof EVENTS)[keyof typeof EVENTS];

export interface TrackerApi {
  getRunning(): Promise<EntryView | null>;
  startTimer(fields: EntryFields): Promise<EntryView>;
  stopTimer(): Promise<EntryView | null>;
  discardTimer(): Promise<boolean>;
  updateRunning(fields: EntryFields): Promise<EntryView | null>;
  continueEntry(id: number): Promise<EntryView>;
  createEntry(fields: EntryFields, span: SpanInput): Promise<EntryView>;
  updateEntry(id: number, fields: EntryFields, span: SpanInput | null): Promise<EntryView>;
  deleteEntry(id: number): Promise<EntryView>;
  restoreEntry(fields: EntryFields, startUtcMs: number, endUtcMs: number): Promise<EntryView>;
  listRecent(days: number): Promise<RecentEntries>;
  weekTotal(): Promise<WeekTotal>;
}

export interface CatalogApi {
  listProjects(includeArchived: boolean): Promise<ProjectView[]>;
  listTags(): Promise<TagView[]>;
  createProject(name: string): Promise<ProjectView>;
  createTag(name: string): Promise<TagView>;
}

export interface ThemeApi {
  getTheme(): Promise<ThemeChoice>;
  setTheme(theme: ThemeChoice): Promise<ThemeChoice>;
}

export interface ProjectsApi {
  getPage(includeArchived: boolean): Promise<ProjectsPage>;
  add(input: ProjectInput): Promise<ProjectView>;
  edit(id: number, input: ProjectInput): Promise<ProjectView>;
  setArchived(id: number, archived: boolean): Promise<ProjectView>;
  remove(id: number): Promise<void>;
}

export interface TagsApi {
  listRows(): Promise<TagRowView[]>;
  remove(id: number): Promise<void>;
}

export interface SettingsApi {
  getSettings(): Promise<SettingsForm>;
  saveSettings(form: SettingsForm): Promise<SettingsSaveResult>;
  salaryPreview(period: PeriodInput | null): Promise<SalaryPreview>;
  databasePath(): Promise<string>;
}

export interface MonthOverrideApi {
  list(): Promise<MonthOverrideView[]>;
  set(yearMonth: string, hours: string): Promise<MonthOverrideView[]>;
  remove(yearMonth: string): Promise<MonthOverrideView[]>;
}

export interface ReportsApi {
  getReport(query: ReportQuery): Promise<ReportView>;
  presets(): Promise<PresetView[]>;
  shiftPeriod(period: PeriodInput, direction: number): Promise<PeriodView>;
}

export interface ExportApi {
  preview(request: ExportRequest): Promise<ExportPreview>;
  save(request: ExportRequest): Promise<ExportSaved | null>;
}

export interface ImportApi {
  pick(): Promise<ImportPreview | null>;
  preview(order: DateOrder): Promise<ImportPreview>;
  commit(order: DateOrder | null): Promise<ImportDone>;
  cancel(): Promise<void>;
}

export interface BackupApi {
  save(): Promise<ExportSaved | null>;
  pickRestore(): Promise<RestorePreview | null>;
  confirmRestore(): Promise<RestoreDone>;
  cancelRestore(): Promise<void>;
}

export interface CalendarApi {
  week(offset: number): Promise<CalendarWeekView>;
}

export interface IdleApi {
  pending(): Promise<IdlePromptView | null>;
  resolve(promptId: number, choice: IdleChoice): Promise<EntryView | null>;
}

export interface EventsApi {
  listen<T>(name: EventName, handler: (payload: T) => void): Promise<() => void>;
}

export interface AppControlApi {
  quit(): Promise<void>;
}
