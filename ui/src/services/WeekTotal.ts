import { AppClock } from "./AppClock";
import { DateText } from "./DateText";
import { LiveMinutes } from "./LiveMinutes";

/** Live preview of the "This week" total; Rust stays the authority for stored entries. */
export class WeekTotal {
  /**
   * Stored week minutes plus the running entry's minutes, rounded half up like Rust's per-entry
   * rounding. An entry belongs to the date it starts on in the work zone, so a timer that started
   * before this week's Monday adds nothing.
   */
  static live(weekMinutes: number, runningStartMs: number | null, nowMs: number): number {
    if (
      runningStartMs === null ||
      AppClock.current().isoDate(runningStartMs) < WeekTotal.monday(nowMs)
    ) {
      return weekMinutes;
    }
    return weekMinutes + LiveMinutes.since(runningStartMs, nowMs);
  }

  /** ISO date of the Monday of the week containing `nowMs`, in the work zone. */
  private static monday(nowMs: number): string {
    const today = AppClock.current().today(nowMs);
    return DateText.iso(DateText.addDays(today, -((today.getDay() + 6) % 7)));
  }
}
