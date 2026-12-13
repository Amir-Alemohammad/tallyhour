import type { CalendarBlockView } from "../types/generated/CalendarBlockView";
import type { CalendarDayView } from "../types/generated/CalendarDayView";
import type { CalendarWeekView } from "../types/generated/CalendarWeekView";
import type { EntryView } from "../types/generated/EntryView";
import { MS_PER_MINUTE, WEEKDAY_SHORT } from "../constants/time";
import { FakeTrackerApi } from "../stores/__tests__/support/FakeTrackerApi";

/** The Task 3 week (Dec 7 – Dec 13, 2026, UTC+3:30) as a `CalendarWeekView`, shared by the calendar UI tests. */
export class CalendarFixture {
  private static readonly ZONE_OFFSET_MINUTES = 210;
  private static readonly WINDOW_START_HOUR = 7;
  private static readonly HOUR_SLOTS = 13;

  /** Wednesday Dec 9, 2026, 10:12 local; the running block started at 09:12. */
  static readonly AS_OF = Date.UTC(2026, 11, 9, 6, 42);

  static week(patch: Partial<CalendarWeekView> = {}): CalendarWeekView {
    return {
      offset: 0,
      label: "Dec 7 – Dec 13, 2026",
      window_minutes: 780,
      hours: CalendarFixture.hours(),
      days: WEEKDAY_SHORT.map((name, index) => CalendarFixture.day(name, index)),
      as_of_utc_ms: CalendarFixture.AS_OF,
      ...patch,
    };
  }

  /** The week a `calendar_week` call asks for; the previous week answers with its own label. */
  static weekFor(payload: unknown): CalendarWeekView {
    const offset = (payload as { offset: number }).offset;
    return CalendarFixture.week(
      offset === -1 ? { offset, label: "Nov 30 – Dec 6, 2026" } : { offset },
    );
  }

  private static hours(): CalendarWeekView["hours"] {
    return Array.from({ length: CalendarFixture.HOUR_SLOTS }, (_, index) => ({
      from: CalendarFixture.clock(CalendarFixture.WINDOW_START_HOUR + index),
      to: CalendarFixture.clock(CalendarFixture.WINDOW_START_HOUR + index + 1),
    }));
  }

  private static clock(hour: number): string {
    return `${String(hour).padStart(2, "0")}:00`;
  }

  private static day(name: string, index: number): CalendarDayView {
    const dayOfMonth = 7 + index;
    const blocks = CalendarFixture.blocks(index);
    const finished = index === 1 ? 150 : 0;
    return {
      date: `2026-12-${String(dayOfMonth).padStart(2, "0")}`,
      label: `${name} ${dayOfMonth}`,
      long_label: `${name}, Dec ${dayOfMonth}`,
      today: index === 2,
      finished_minutes: finished,
      total_label: index === 1 ? "2:30" : "0:00",
      blocks,
    };
  }

  private static blocks(dayIndex: number): CalendarBlockView[] {
    if (dayIndex === 1) return [CalendarFixture.sprint(), CalendarFixture.overlap()];
    if (dayIndex === 2) return [CalendarFixture.running()];
    return [];
  }

  private static sprint(): CalendarBlockView {
    const entry = FakeTrackerApi.view({
      id: 1,
      description: "Sprint",
      ...CalendarFixture.span(2, 9, 0, 90),
    });
    return CalendarFixture.block(entry, "Sprint", "09:00–10:30", 120, 90, 0);
  }

  private static overlap(): CalendarBlockView {
    const entry = FakeTrackerApi.view({
      id: 4,
      description: "Review",
      ...CalendarFixture.span(2, 10, 0, 60),
    });
    return CalendarFixture.block(entry, "Review", "10:00–11:00", 180, 60, 1);
  }

  private static running(): CalendarBlockView {
    const entry = FakeTrackerApi.view({
      id: 9,
      description: "Live work",
      start_utc_ms: CalendarFixture.AS_OF - 60 * MS_PER_MINUTE,
      end_utc_ms: null,
      minutes: null,
      from: "09:12",
      to: null,
    });
    return {
      ...CalendarFixture.block(entry, "Live work", "running · 09:12–now", 132, 60, 0, 1),
      live: { visible_minutes: 60, limit_minutes: 648 },
    };
  }

  private static block(
    entry: EntryView,
    label: string,
    sub: string,
    top: number,
    height: number,
    column: number,
    columns = 2,
  ): CalendarBlockView {
    return {
      entry,
      label,
      sub,
      top,
      height,
      column,
      columns,
      cut_top: false,
      cut_bottom: false,
      live: null,
    };
  }

  /** Start and end for a local wall-clock span on `Dec <7 + dayIndex>`. */
  private static span(dayIndex: number, hour: number, minute: number, length: number) {
    const start =
      Date.UTC(2026, 11, 7 + dayIndex, hour, minute) -
      CalendarFixture.ZONE_OFFSET_MINUTES * MS_PER_MINUTE;
    return { start_utc_ms: start, end_utc_ms: start + length * MS_PER_MINUTE };
  }
}
