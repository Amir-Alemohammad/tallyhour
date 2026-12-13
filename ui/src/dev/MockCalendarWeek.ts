import { MOCK_CALENDAR } from "../constants/mock";
import { DAYS_PER_WEEK, MINUTES_PER_HOUR, WEEKDAY_SHORT } from "../constants/time";
import { DateText } from "../services/DateText";
import { DurationText } from "../services/DurationText";
import { TimeText } from "../services/TimeText";
import type { CalendarBlockView } from "../types/generated/CalendarBlockView";
import type { CalendarDayView } from "../types/generated/CalendarDayView";
import type { CalendarWeekView } from "../types/generated/CalendarWeekView";
import type { EntryView } from "../types/generated/EntryView";
import type { HourSlotView } from "../types/generated/HourSlotView";
import type { MockEntry } from "../types/mock";
import { MockBlockLayout } from "./MockBlockLayout";
import { MockCalendar } from "./MockCalendar";
import type { MockDb } from "./MockDb";
import { MockPeriods } from "./MockPeriods";
import type { MockViews } from "./MockViews";

/**
 * The Calendar screen's week. Sanctioned Rust-authoritative duplicate (ruling F12) of
 * `CalendarService` and `CalendarWeekMapper`, only for the dev mock.
 */
export class MockCalendarWeek {
  constructor(
    private readonly db: MockDb,
    private readonly views: MockViews,
    private readonly now: () => number,
  ) {}

  week(offset: number): CalendarWeekView {
    const today = this.today();
    const monday = DateText.addDays(MockCalendar.mondayOf(today), DAYS_PER_WEEK * offset);
    const sunday = DateText.addDays(monday, DAYS_PER_WEEK - 1);
    const days = Array.from({ length: DAYS_PER_WEEK }, (_, n) =>
      this.day(DateText.addDays(monday, n), today),
    );
    return {
      offset,
      label: MockPeriods.label(monday, sunday),
      window_minutes: MockCalendarWeek.windowMinutes(),
      hours: MockCalendarWeek.hours(),
      days,
      as_of_utc_ms: this.now(),
    };
  }

  /** Local midnight of the current day. */
  private today(): Date {
    return DateText.addDays(new Date(this.now()), 0);
  }

  private day(date: Date, today: Date): CalendarDayView {
    const iso = DateText.iso(date);
    const own = this.db.entries
      .filter((entry) => DateText.iso(new Date(entry.start_utc_ms)) === iso)
      .sort((a, b) => a.start_utc_ms - b.start_utc_ms || a.id - b.id)
      .map((entry) => ({ entry, view: this.views.entry(entry) }));
    const finished = own.reduce((sum, { view }) => sum + (view.minutes ?? 0), 0);
    return {
      date: iso,
      label: `${WEEKDAY_SHORT[(date.getDay() + 6) % 7]} ${date.getDate()}`,
      long_label: DateText.dayLabel(date, date),
      today: iso === DateText.iso(today),
      finished_minutes: finished,
      total_label: DurationText.hm(finished),
      blocks: this.layout(date, own),
    };
  }

  private layout(date: Date, own: { entry: MockEntry; view: EntryView }[]): CalendarBlockView[] {
    const blocks = own.map(({ entry, view }) => this.block(date, entry, view));
    const slots = MockBlockLayout.columns(blocks.map((b) => [b.top, b.top + b.height]));
    blocks.forEach((block, index) => Object.assign(block, slots[index]));
    return blocks.sort((a, b) => a.top - b.top || a.column - b.column);
  }

  private block(date: Date, entry: MockEntry, view: EntryView): CalendarBlockView {
    const running = entry.end_utc_ms === null;
    const endMs = entry.end_utc_ms ?? Math.max(this.now(), entry.start_utc_ms);
    const span = MockBlockLayout.span(date.getTime(), entry.start_utc_ms, endMs);
    return {
      entry: view,
      label: view.description.trim() === "" ? view.project_name : view.description.trim(),
      sub: MockCalendarWeek.sub(entry.start_utc_ms, endMs, running),
      top: span.top,
      height: span.height,
      column: 0,
      columns: 1,
      cut_top: span.cut_top,
      cut_bottom: span.cut_bottom,
      live: running
        ? {
            visible_minutes: span.visible,
            limit_minutes: MockCalendarWeek.windowMinutes() - span.top,
          }
        : null,
    };
  }

  private static windowMinutes(): number {
    return (MOCK_CALENDAR.endHour - MOCK_CALENDAR.firstHour) * MINUTES_PER_HOUR;
  }

  private static sub(startMs: number, endMs: number, running: boolean): string {
    const from = TimeText.clock(new Date(startMs));
    const to = TimeText.clock(new Date(endMs));
    const { runningPrefix, runningEnd, timeSeparator } = MOCK_CALENDAR;
    return running
      ? `${runningPrefix}${from}${timeSeparator}${runningEnd}`
      : `${from}${timeSeparator}${to}`;
  }

  private static hours(): HourSlotView[] {
    const clock = (hour: number) => `${String(hour).padStart(2, "0")}:00`;
    return Array.from({ length: MOCK_CALENDAR.endHour - MOCK_CALENDAR.firstHour }, (_, i) => ({
      from: clock(MOCK_CALENDAR.firstHour + i),
      to: clock(MOCK_CALENDAR.firstHour + i + 1),
    }));
  }
}
