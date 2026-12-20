import { MOCK_NO_PROJECT_COLOR, MOCK_RANGE_SEPARATOR, MOCK_TODAY_PREFIX } from "../constants/mock";
import { NO_PROJECT_LABEL } from "../constants/tracker";
import { DateText } from "../services/DateText";
import { DurationText } from "../services/DurationText";
import { AppClock } from "../services/AppClock";
import type { DayGroupView } from "../types/generated/DayGroupView";
import type { EntryView } from "../types/generated/EntryView";
import type { ProjectView } from "../types/generated/ProjectView";
import type { TagView } from "../types/generated/TagView";
import type { MockEntry } from "../types/mock";
import { MockSpan } from "./MockSpan";

/**
 * Dev-only mirror of the Rust `EntryViewMapper` and `RecentEntriesBuilder`.
 * Rust stays the authority; this only has to look right in the browser.
 */
export class MockViews {
  constructor(
    private readonly projects: () => ProjectView[],
    private readonly tags: () => TagView[],
  ) {}

  optional(entry: MockEntry | null): EntryView | null {
    return entry === null ? null : this.entry(entry);
  }

  entry(entry: MockEntry): EntryView {
    const project = this.projects().find((p) => p.id === entry.project_id);
    const zone = AppClock.current();
    const from = zone.clock(entry.start_utc_ms);
    const to = entry.end_utc_ms === null ? null : zone.clock(entry.end_utc_ms);
    const minutes =
      entry.end_utc_ms === null ? null : MockSpan.minutes(entry.start_utc_ms, entry.end_utc_ms);
    const seconds =
      entry.end_utc_ms === null ? null : MockSpan.seconds(entry.start_utc_ms, entry.end_utc_ms);
    return {
      ...entry,
      tag_ids: [...entry.tag_ids].sort((a, b) => a - b),
      project_name: project?.name ?? NO_PROJECT_LABEL,
      project_color: project?.color ?? MOCK_NO_PROJECT_COLOR,
      tag_names: this.tagNames(entry.tag_ids),
      date: zone.isoDate(entry.start_utc_ms),
      from,
      to,
      minutes,
      range_label: to === null ? "" : `${from}${MOCK_RANGE_SEPARATOR}${to}`,
      duration_label: seconds === null ? "" : DurationText.hmsOfSeconds(seconds),
    };
  }

  /** Finished entries grouped by local start day, newest day and entry first. */
  days(entries: MockEntry[], today: Date): DayGroupView[] {
    const byDay = new Map<string, EntryView[]>();
    const newestFirst = [...entries].sort((a, b) => b.start_utc_ms - a.start_utc_ms);
    for (const view of newestFirst.map((e) => this.entry(e))) {
      byDay.set(view.date, [...(byDay.get(view.date) ?? []), view]);
    }
    return [...byDay.entries()].map(([date, views]) => this.group(date, views, today));
  }

  private group(date: string, entries: EntryView[], today: Date): DayGroupView {
    const total = entries.reduce((sum, e) => sum + (e.minutes ?? 0), 0);
    const totalSeconds = entries.reduce(
      (sum, e) =>
        sum + (e.end_utc_ms === null ? 0 : MockSpan.seconds(e.start_utc_ms, e.end_utc_ms)),
      0,
    );
    const day = DateText.parse(date)!;
    // Passing the day itself as "today" keeps the year off, like the Rust label.
    const label = DateText.dayLabel(day, day);
    const isToday = date === DateText.iso(today);
    return {
      date,
      label: isToday ? `${MOCK_TODAY_PREFIX}${label}` : label,
      total_minutes: total,
      total_label: DurationText.hmsOfSeconds(totalSeconds),
      entries,
    };
  }

  private tagNames(ids: number[]): string[] {
    return this.tags()
      .filter((t) => ids.includes(t.id))
      .map((t) => t.name)
      .sort((a, b) => a.toLowerCase().localeCompare(b.toLowerCase()));
  }
}
