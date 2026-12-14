import { MOCK_MAX_RECENT_DAYS, MOCK_RUNNING_ENTRY_SPAN } from "../constants/mock";
import { DateText } from "../services/DateText";
import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { RecentEntries } from "../types/generated/RecentEntries";
import type { SpanInput } from "../types/generated/SpanInput";
import type { WeekTotal as WeekTotalView } from "../types/generated/WeekTotal";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import { MockSpan } from "./MockSpan";
import type { MockViews } from "./MockViews";

/** The finished-entry commands (`create_entry`, `list_recent`, …) over the mock tables. */
export class MockEntries {
  constructor(
    private readonly db: MockDb,
    private readonly views: MockViews,
    private readonly now: () => number,
  ) {}

  create(fields: EntryFields, span: SpanInput): EntryView {
    const [start, end] = MockSpan.resolve(span);
    return this.restore(fields, start, end);
  }

  /** Without a span the stored start and end stay as they are. */
  update(id: number, fields: EntryFields, span: SpanInput | null): EntryView {
    const entry = this.db.get(id);
    if (span === null) {
      return this.views.entry(this.db.update(entry, fields, entry.start_utc_ms, entry.end_utc_ms));
    }
    if (entry.end_utc_ms === null) throw MockError.invalid(MOCK_RUNNING_ENTRY_SPAN);
    const [start, end] = MockSpan.resolve(span);
    return this.views.entry(this.db.update(entry, fields, start, end));
  }

  delete(id: number): EntryView {
    const view = this.views.entry(this.db.get(id));
    this.db.remove(id);
    return view;
  }

  restore(fields: EntryFields, start: number, end: number): EntryView {
    return this.views.entry(this.db.insert(fields, start, end));
  }

  recent(days: number): RecentEntries {
    const dayCount = Math.min(Math.max(days, 1), MOCK_MAX_RECENT_DAYS);
    const today = new Date(this.now());
    const firstMs = DateText.addDays(today, 1 - dayCount).getTime();
    const tomorrowMs = DateText.addDays(today, 1).getTime();
    const finished = this.db.finished();
    const inWindow = finished.filter(
      (e) => e.start_utc_ms >= firstMs && e.start_utc_ms < tomorrowMs,
    );
    const older = finished.some((e) => e.start_utc_ms < firstMs);
    return {
      days: this.views.days(inWindow, today),
      day_count: dayCount,
      has_more: dayCount < MOCK_MAX_RECENT_DAYS && older,
    };
  }

  /** Minutes of finished entries starting this week; the UI adds the running time. */
  weekTotal(): WeekTotalView {
    const mondayMs = this.mondayStartMs();
    const minutes = this.db
      .finished()
      .filter((e) => e.start_utc_ms >= mondayMs)
      .reduce((sum, e) => sum + MockSpan.minutes(e.start_utc_ms, e.end_utc_ms!), 0);
    return { minutes };
  }

  private mondayStartMs(): number {
    const now = new Date(this.now());
    return DateText.addDays(now, -((now.getDay() + 6) % 7)).getTime();
  }
}
