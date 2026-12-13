import {
  MOCK_EMPTY_PROJECT_NAME,
  MOCK_EMPTY_TAG_NAME,
  MOCK_PROJECT_PALETTE,
} from "../constants/mock";
import type { ProjectView } from "../types/generated/ProjectView";
import type { TagView } from "../types/generated/TagView";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { MockProject } from "../types/mock";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import { MockProjects } from "./MockProjects";
import { MockSort } from "./MockSort";

/** The project, tag and theme commands over the mock tables. */
export class MockCatalog {
  constructor(private readonly db: MockDb) {}

  projects(includeArchived: boolean): ProjectView[] {
    const visible = this.db.projects.filter((p) => includeArchived || !p.archived);
    return MockSort.byName(visible).map(MockProjects.view);
  }

  tags(): TagView[] {
    return MockSort.byName(this.db.tags);
  }

  /** Quick create: billable by default and the next palette color. */
  createProject(name: string): ProjectView {
    const trimmed = MockCatalog.required(name, MOCK_EMPTY_PROJECT_NAME);
    if (MockCatalog.find(this.db.projects, trimmed)) throw MockError.duplicate(trimmed);
    const color = MOCK_PROJECT_PALETTE[this.db.projects.length % MOCK_PROJECT_PALETTE.length];
    const project = {
      id: this.nextId(this.db.projects),
      name: trimmed,
      color,
      billable_default: true,
      archived: false,
      estimate_minutes: null,
    };
    this.db.projects.push(project);
    return MockProjects.view(project);
  }

  /** The project named so, archived or not, ignoring case. */
  projectNamed(name: string): MockProject | undefined {
    return MockCatalog.find(this.db.projects, name);
  }

  /** Returns the tag already named so (ignoring case), or creates it. */
  createTag(name: string): TagView {
    const trimmed = MockCatalog.required(name, MOCK_EMPTY_TAG_NAME);
    const existing = MockCatalog.find(this.db.tags, trimmed);
    if (existing) return existing;
    const tag = { id: this.nextId(this.db.tags), name: trimmed };
    this.db.tags.push(tag);
    return tag;
  }

  theme(): ThemeChoice {
    return this.db.theme;
  }

  setTheme(theme: ThemeChoice): ThemeChoice {
    this.db.theme = theme;
    return theme;
  }

  private nextId(rows: { id: number }[]): number {
    return Math.max(0, ...rows.map((row) => row.id)) + 1;
  }

  private static required(name: string, emptyMessage: string): string {
    const trimmed = name.trim();
    if (!trimmed) throw MockError.invalid(emptyMessage);
    return trimmed;
  }

  private static find<T extends { name: string }>(rows: T[], name: string): T | undefined {
    return rows.find((row) => row.name.toLowerCase() === name.toLowerCase());
  }
}
