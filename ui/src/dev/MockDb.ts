import type { EntryFields } from "../types/generated/EntryFields";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { TagView } from "../types/generated/TagView";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { MockEntry, MockProject } from "../types/mock";
import { MOCK_SEED_SETTINGS } from "../constants/mock";
import { MockError } from "./MockError";
import { MockSeed } from "./MockSeed";

/** The mock's in-memory tables, seeded like the mockup. */
export class MockDb {
  projects: MockProject[];
  tags: TagView[];
  entries: MockEntry[];
  theme: ThemeChoice = "dark";
  settings: SettingsForm = { ...MOCK_SEED_SETTINGS };
  /** Required hours by `YYYY-MM`. */
  overrides = new Map<string, number>();
  private nextEntryId: number;

  constructor(nowMs: number) {
    const seed = new MockSeed(nowMs);
    this.projects = seed.projects();
    this.tags = seed.tags();
    this.entries = seed.timeEntries();
    this.nextEntryId = this.entries.length + 1;
  }

  running(): MockEntry | null {
    return this.entries.find((e) => e.end_utc_ms === null) ?? null;
  }

  finished(): MockEntry[] {
    return this.entries.filter((e) => e.end_utc_ms !== null);
  }

  get(id: number): MockEntry {
    const entry = this.entries.find((e) => e.id === id);
    if (!entry) throw MockError.notFound();
    return entry;
  }

  insert(fields: EntryFields, start: number, end: number | null): MockEntry {
    const entry = {
      ...MockDb.copy(fields),
      id: this.nextEntryId++,
      start_utc_ms: start,
      end_utc_ms: end,
    };
    this.entries.push(entry);
    return entry;
  }

  /** Replaces the stored entry's fields and times in place. */
  update(entry: MockEntry, fields: EntryFields, start: number, end: number | null): MockEntry {
    Object.assign(entry, MockDb.copy(fields), { start_utc_ms: start, end_utc_ms: end });
    return entry;
  }

  /** Drops every entry, the running one included; ids keep counting up. */
  clearEntries(): void {
    this.entries = [];
  }

  remove(id: number): void {
    this.entries = this.entries.filter((e) => e.id !== id);
  }

  static fieldsOf(entry: MockEntry): EntryFields {
    const { description, project_id, tag_ids, billable } = entry;
    return { description, project_id, tag_ids: [...tag_ids], billable };
  }

  private static copy(fields: EntryFields): EntryFields {
    return { ...fields, tag_ids: [...fields.tag_ids] };
  }
}
