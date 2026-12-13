import {
  MOCK_EMPTY_PROJECT_NAME,
  MOCK_FULL_PERCENT,
  MOCK_HEX_COLOR,
  MOCK_INVALID_PROJECT_COLOR,
  MOCK_INVALID_PROJECT_ESTIMATE,
  MOCK_MAX_ESTIMATE_HOURS,
  MOCK_PROJECT_PALETTE,
} from "../constants/mock";
import { MINUTES_PER_HOUR } from "../constants/time";
import { DurationText } from "../services/DurationText";
import type { ProjectInput } from "../types/generated/ProjectInput";
import type { ProjectRowView } from "../types/generated/ProjectRowView";
import type { ProjectsPage } from "../types/generated/ProjectsPage";
import type { ProjectView } from "../types/generated/ProjectView";
import type { MockEntry, MockProject } from "../types/mock";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import { MockSort } from "./MockSort";
import { MockSpan } from "./MockSpan";

/**
 * The Projects screen commands over the mock tables: sanctioned Rust-authoritative
 * duplicate (ruling F12) of `ProjectService` and `ProjectRowMapper`, never bundled in production.
 */
export class MockProjects {
  constructor(
    private readonly db: MockDb,
    private readonly now: () => number,
  ) {}

  static view(project: MockProject): ProjectView {
    const { id, name, color, billable_default, archived } = project;
    return { id, name, color, billable_default, archived };
  }

  page(includeArchived: boolean): ProjectsPage {
    const month = this.minutesBy((e) => this.inThisMonth(e));
    const total = this.minutesBy(() => true);
    const visible = this.db.projects.filter((p) => includeArchived || !p.archived);
    return {
      rows: MockSort.byName(visible).map((p) =>
        MockProjects.row(p, month.get(p.id) ?? 0, total.get(p.id) ?? 0),
      ),
      palette: [...MOCK_PROJECT_PALETTE],
      next_color: MOCK_PROJECT_PALETTE[this.db.projects.length % MOCK_PROJECT_PALETTE.length],
    };
  }

  add(input: ProjectInput): ProjectView {
    const checked = this.checked(input, null);
    const project: MockProject = {
      id: Math.max(0, ...this.db.projects.map((p) => p.id)) + 1,
      archived: false,
      ...checked,
    };
    this.db.projects.push(project);
    return MockProjects.view(project);
  }

  /** The project stays archived or active as it was. */
  edit(id: number, input: ProjectInput): ProjectView {
    const project = this.get(id);
    return MockProjects.view(Object.assign(project, this.checked(input, id)));
  }

  setArchived(id: number, archived: boolean): ProjectView {
    const project = this.get(id);
    project.archived = archived;
    return MockProjects.view(project);
  }

  remove(id: number): null {
    this.get(id);
    if (this.db.entries.some((e) => e.project_id === id)) throw MockError.projectHasEntries();
    this.db.projects = this.db.projects.filter((p) => p.id !== id);
    return null;
  }

  private get(id: number): MockProject {
    const project = this.db.projects.find((p) => p.id === id);
    if (!project) throw MockError.notFound();
    return project;
  }

  private checked(input: ProjectInput, selfId: number | null) {
    const name = input.name.trim();
    if (!name) throw MockError.invalid(MOCK_EMPTY_PROJECT_NAME);
    if (!MOCK_HEX_COLOR.test(input.color)) throw MockError.invalid(MOCK_INVALID_PROJECT_COLOR);
    const hours = MockProjects.estimateHours(input.estimate_hours);
    const taken = this.db.projects.some(
      (p) => p.id !== selfId && p.name.toLowerCase() === name.toLowerCase(),
    );
    if (taken) throw MockError.duplicate(name);
    return {
      name,
      color: input.color,
      billable_default: input.billable_default,
      estimate_minutes: hours > 0 ? hours * MINUTES_PER_HOUR : null,
    };
  }

  private static estimateHours(text: string): number {
    const typed = text.trim();
    const hours = /^\d+$/.test(typed) ? Number(typed) : NaN;
    if (!(hours <= MOCK_MAX_ESTIMATE_HOURS)) throw MockError.invalid(MOCK_INVALID_PROJECT_ESTIMATE);
    return hours;
  }

  private minutesBy(include: (entry: MockEntry) => boolean): Map<number, number> {
    const minutes = new Map<number, number>();
    for (const entry of this.db.finished()) {
      if (entry.project_id === null || !include(entry)) continue;
      const own = MockSpan.minutes(entry.start_utc_ms, entry.end_utc_ms!);
      minutes.set(entry.project_id, (minutes.get(entry.project_id) ?? 0) + own);
    }
    return minutes;
  }

  /** Entries count in the local month they start in. */
  private inThisMonth(entry: MockEntry): boolean {
    const today = new Date(this.now());
    const start = new Date(entry.start_utc_ms);
    return start.getFullYear() === today.getFullYear() && start.getMonth() === today.getMonth();
  }

  private static row(project: MockProject, month: number, total: number): ProjectRowView {
    const estimate = project.estimate_minutes;
    return {
      ...MockProjects.view(project),
      estimate_hours: estimate === null ? null : Math.floor(estimate / MINUTES_PER_HOUR),
      month_minutes: month,
      month_label: DurationText.hm(month),
      estimate_percent: estimate === null ? null : MockProjects.percent(total, estimate),
      estimate_label: estimate === null ? null : MockProjects.label(total, estimate),
    };
  }

  /** Whole percent of the estimate used, floored and capped at 100. */
  private static percent(total: number, estimate: number): number {
    return Math.min(MOCK_FULL_PERCENT, Math.floor((total * MOCK_FULL_PERCENT) / estimate));
  }

  private static label(total: number, estimate: number): string {
    const worked = Math.floor((total + MINUTES_PER_HOUR / 2) / MINUTES_PER_HOUR);
    return `${worked} of ${Math.floor(estimate / MINUTES_PER_HOUR)} h, all time`;
  }
}
