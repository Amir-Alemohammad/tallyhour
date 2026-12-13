import {
  HOURS_PER_DAY,
  MINUTES_PER_DAY,
  MINUTES_PER_HOUR,
  STRICT_TIME_PATTERN,
  TIME_PATTERN,
} from "../constants/time";

/** Preview counterpart of the Rust `LocalSpan`; Rust stays the authority on save. */
export class TimeText {
  /** `930`, `9:30`, `9.30`, `1745` become `HH:MM`; anything else is returned unchanged. */
  static normalize(text: string): string {
    const match = TIME_PATTERN.exec(text.trim());
    if (!match) return text;
    const hours = Number(match[1]);
    const minutes = Number(match[2] ?? 0);
    return TimeText.inRange(hours, minutes) ? TimeText.format(hours, minutes) : text;
  }

  /** The local wall-clock time of `date` as `HH:MM`. */
  static clock(date: Date): string {
    return TimeText.format(date.getHours(), date.getMinutes());
  }

  static isValid(text: string): boolean {
    return TimeText.toMinutes(text) !== null;
  }

  /** Minutes from `from` to `to`; an earlier `to` means the next day. */
  static spanMinutes(from: string, to: string): number | null {
    const start = TimeText.toMinutes(from);
    const end = TimeText.toMinutes(to);
    if (start === null || end === null) return null;
    return end < start ? end + MINUTES_PER_DAY - start : end - start;
  }

  /** `HH:MM` from whole hours and minutes. */
  static format(hours: number, minutes: number): string {
    return `${String(hours).padStart(2, "0")}:${String(minutes).padStart(2, "0")}`;
  }

  private static toMinutes(text: string): number | null {
    const match = STRICT_TIME_PATTERN.exec(text);
    if (!match) return null;
    const hours = Number(match[1]);
    const minutes = Number(match[2]);
    return TimeText.inRange(hours, minutes) ? hours * MINUTES_PER_HOUR + minutes : null;
  }

  private static inRange(hours: number, minutes: number): boolean {
    return hours < HOURS_PER_DAY && minutes < MINUTES_PER_HOUR;
  }
}
