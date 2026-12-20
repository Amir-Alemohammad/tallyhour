import { MINUTES_PER_HOUR, MS_PER_SECOND, SECONDS_PER_MINUTE } from "../constants/time";

export class DurationText {
  /** Minutes as `H:MM`; negatives clamp to `0:00`. */
  static hm(minutes: number): string {
    const total = Math.max(0, Math.round(minutes));
    const hours = Math.floor(total / MINUTES_PER_HOUR);
    return `${hours}:${DurationText.pad(total % MINUTES_PER_HOUR)}`;
  }

  /** Milliseconds as a running clock `H:MM:SS`, whole seconds floored. */
  static hms(ms: number): string {
    const totalSeconds = Math.max(0, Math.floor(ms / MS_PER_SECOND));
    const totalMinutes = Math.floor(totalSeconds / SECONDS_PER_MINUTE);
    const hours = Math.floor(totalMinutes / MINUTES_PER_HOUR);
    const minutes = DurationText.pad(totalMinutes % MINUTES_PER_HOUR);
    return `${hours}:${minutes}:${DurationText.pad(totalSeconds % SECONDS_PER_MINUTE)}`;
  }

  /** Whole seconds as a clock `H:MM:SS`; negatives clamp to `0:00:00`. */
  static hmsOfSeconds(seconds: number): string {
    return DurationText.hms(seconds * MS_PER_SECOND);
  }

  private static pad(value: number): string {
    return String(value).padStart(2, "0");
  }
}
