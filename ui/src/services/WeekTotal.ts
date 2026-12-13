import { DateText } from "./DateText";
import { LiveMinutes } from "./LiveMinutes";

/** Live preview of the "This week" total; Rust stays the authority for stored entries. */
export class WeekTotal {
  /**
   * Stored week minutes plus the running entry's minutes, rounded half up like Rust's per-entry
   * rounding. An entry belongs to the date it starts on, so a timer that started before this
   * week's Monday adds nothing.
   */
  static live(weekMinutes: number, runningStartMs: number | null, nowMs: number): number {
    if (runningStartMs === null || runningStartMs < WeekTotal.mondayStartMs(nowMs)) {
      return weekMinutes;
    }
    return weekMinutes + LiveMinutes.since(runningStartMs, nowMs);
  }

  /** Local midnight of the Monday of the week containing `nowMs`. */
  static mondayStartMs(nowMs: number): number {
    const now = new Date(nowMs);
    const daysSinceMonday = (now.getDay() + 6) % 7;
    return DateText.addDays(now, -daysSinceMonday).getTime();
  }
}
