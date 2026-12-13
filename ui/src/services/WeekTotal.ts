import { MS_PER_SECOND, SECONDS_PER_MINUTE } from "../constants/time";
import { DateText } from "./DateText";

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
    const elapsed = Math.max(0, nowMs - runningStartMs);
    return weekMinutes + Math.round(elapsed / (MS_PER_SECOND * SECONDS_PER_MINUTE));
  }

  /** Local midnight of the Monday of the week containing `nowMs`. */
  static mondayStartMs(nowMs: number): number {
    const now = new Date(nowMs);
    const daysSinceMonday = (now.getDay() + 6) % 7;
    return DateText.addDays(now, -daysSinceMonday).getTime();
  }
}
