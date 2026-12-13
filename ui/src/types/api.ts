import type { EntryFields } from "./generated/EntryFields";
import type { EntryView } from "./generated/EntryView";
import type { ProjectView } from "./generated/ProjectView";
import type { RecentEntries } from "./generated/RecentEntries";
import type { SpanInput } from "./generated/SpanInput";
import type { TagView } from "./generated/TagView";
import type { ThemeChoice } from "./generated/ThemeChoice";
import type { WeekTotal } from "./generated/WeekTotal";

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
