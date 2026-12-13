import { DAYS_PER_WEEK, MONTH_LONG, MONTHS_PER_YEAR, SATURDAY, SUNDAY } from "../constants/time";
import type { CalendarCell } from "../types/calendar";
import { DateText } from "./DateText";

export class CalendarMonth {
  /** Leading blanks make Monday the first column. */
  static cells(year: number, month0: number): CalendarCell[] {
    const blanks = (new Date(year, month0, 1).getDay() + DAYS_PER_WEEK - 1) % DAYS_PER_WEEK;
    const length = new Date(year, month0 + 1, 0).getDate();
    const lead = Array.from({ length: blanks }, () => ({
      day: null,
      iso: null,
      date: null,
      weekend: false,
    }));
    const days = Array.from({ length }, (_, index) =>
      CalendarMonth.dayCell(year, month0, index + 1),
    );
    return [...lead, ...days];
  }

  /** Months since year 0, the single number a view cursor steps through. */
  static monthIndex(date: Date): number {
    return date.getFullYear() * MONTHS_PER_YEAR + date.getMonth();
  }

  static yearOf(index: number): number {
    return Math.floor(index / MONTHS_PER_YEAR);
  }

  static monthOf(index: number): number {
    return index % MONTHS_PER_YEAR;
  }

  static title(year: number, month0: number): string {
    return `${MONTH_LONG[month0]} ${year}`;
  }

  private static dayCell(year: number, month0: number, day: number): CalendarCell {
    const date = new Date(year, month0, day);
    const weekday = date.getDay();
    return {
      day,
      iso: DateText.iso(date),
      date,
      weekend: weekday === SATURDAY || weekday === SUNDAY,
    };
  }
}
