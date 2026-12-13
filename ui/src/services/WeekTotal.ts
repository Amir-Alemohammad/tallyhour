import { MS_PER_SECOND, SECONDS_PER_MINUTE } from "../constants/time";
import { DateText } from "./DateText";

/** Live preview of the "This week" total; Rust stays the authority for stored entries. */
export class WeekTotal {
  /** Stored week minutes plus the running entry's whole minutes since this Monday 00:00 local. */
  static live(weekMinutes: number, runningStartMs: number | null, nowMs: number): number {
    if (runningStartMs === null) return weekMinutes;
    const since = Math.max(runningStartMs, WeekTotal.mondayStartMs(nowMs));
    const elapsed = Math.max(0, nowMs - since);
    return weekMinutes + Math.floor(elapsed / (MS_PER_SECOND * SECONDS_PER_MINUTE));
  }

  /** Local midnight of the Monday of the week containing `nowMs`. */
  static mondayStartMs(nowMs: number): number {
    const now = new Date(nowMs);
    const daysSinceMonday = (now.getDay() + 6) % 7;
    return DateText.addDays(now, -daysSinceMonday).getTime();
  }
}
