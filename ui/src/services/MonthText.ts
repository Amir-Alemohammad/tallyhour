import { MONTH_SHORT, MONTHS_PER_YEAR } from "../constants/time";
import type { YearMonthParts } from "../types/calendar";

/** TS display twin of the Rust `YYYY-MM` month text, like `DateText` for days. */
export class MonthText {
  /** Strict `YYYY-MM` with month 01-12, or `null`. */
  static parse(text: string): YearMonthParts | null {
    const match = /^(\d{4})-(\d{2})$/.exec(text);
    if (!match) return null;
    const month = Number(match[2]);
    if (month < 1 || month > MONTHS_PER_YEAR) return null;
    return { year: Number(match[1]), month0: month - 1 };
  }

  static format({ year, month0 }: YearMonthParts): string {
    return `${String(year).padStart(4, "0")}-${String(month0 + 1).padStart(2, "0")}`;
  }

  /** `Nov 2026`, or the text itself when it is not a month. */
  static label(text: string): string {
    const parts = MonthText.parse(text);
    return parts ? `${MONTH_SHORT[parts.month0]} ${parts.year}` : text;
  }

  static of(date: Date): string {
    return MonthText.format({ year: date.getFullYear(), month0: date.getMonth() });
  }
}
