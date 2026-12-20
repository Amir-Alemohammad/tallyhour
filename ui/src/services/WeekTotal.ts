import { AppClock } from "./AppClock";
import { DateText } from "./DateText";
import { MS_PER_SECOND } from "../constants/time";

/** Live preview of the "This week" total; Rust stays the authority for stored entries. */
export class WeekTotal {
  /**
   * Stored week seconds plus the running entry's whole seconds, floored like Rust's per-entry
   * seconds. An entry belongs to the date it starts on in the work zone, so a timer that started
   * before this week's Monday adds nothing.
   */
  static live(weekSeconds: number, runningStartMs: number | null, nowMs: number): number {
    if (
      runningStartMs === null ||
      AppClock.current().isoDate(runningStartMs) < WeekTotal.monday(nowMs)
    ) {
      return weekSeconds;
    }
    return weekSeconds + Math.floor(Math.max(0, nowMs - runningStartMs) / MS_PER_SECOND);
  }

  /** ISO date of the Monday of the week containing `nowMs`, in the work zone. */
  private static monday(nowMs: number): string {
    const today = AppClock.current().today(nowMs);
    return DateText.iso(DateText.addDays(today, -((today.getDay() + 6) % 7)));
  }
}
