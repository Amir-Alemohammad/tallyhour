import { MONTH_SHORT, WEEKDAY_SHORT } from "../constants/time";

export class DateText {
  static iso(date: Date): string {
    const month = String(date.getMonth() + 1).padStart(2, "0");
    const day = String(date.getDate()).padStart(2, "0");
    return `${date.getFullYear()}-${month}-${day}`;
  }

  /** Local midnight of an ISO date, or `null` when the text is not a real date. */
  static parse(iso: string): Date | null {
    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(iso);
    if (!match) return null;
    const [year, month, day] = [Number(match[1]), Number(match[2]), Number(match[3])];
    const date = new Date(year, month - 1, day);
    const real =
      date.getFullYear() === year && date.getMonth() === month - 1 && date.getDate() === day;
    return real ? date : null;
  }

  static addDays(date: Date, n: number): Date {
    return new Date(date.getFullYear(), date.getMonth(), date.getDate() + n);
  }

  /** `Fri, Dec 11`, plus `, 2025` when the year differs from today's. */
  static dayLabel(date: Date, today: Date): string {
    const weekday = WEEKDAY_SHORT[(date.getDay() + 6) % 7];
    const year = date.getFullYear() === today.getFullYear() ? "" : `, ${date.getFullYear()}`;
    return `${weekday}, ${MONTH_SHORT[date.getMonth()]} ${date.getDate()}${year}`;
  }

  /** `Nov 1, 2026`. */
  static full(date: Date): string {
    return `${MONTH_SHORT[date.getMonth()]} ${date.getDate()}, ${date.getFullYear()}`;
  }
}
