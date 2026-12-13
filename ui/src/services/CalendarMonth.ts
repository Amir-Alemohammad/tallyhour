import { MONTH_LONG } from "../constants/time";
import type { CalendarCell } from "../types/calendar";
import { DateText } from "./DateText";

const DAYS_PER_WEEK = 7;
const SATURDAY = 6;
const SUNDAY = 0;

export class CalendarMonth {
  /** Leading blanks make Monday the first column. */
  static cells(year: number, month0: number): CalendarCell[] {
    const blanks = (new Date(year, month0, 1).getDay() + DAYS_PER_WEEK - 1) % DAYS_PER_WEEK;
    const length = new Date(year, month0 + 1, 0).getDate();
    const lead = Array.from({ length: blanks }, () => ({ day: null, iso: null, weekend: false }));
    const days = Array.from({ length }, (_, index) =>
      CalendarMonth.dayCell(year, month0, index + 1),
    );
    return [...lead, ...days];
  }

  static title(year: number, month0: number): string {
    return `${MONTH_LONG[month0]} ${year}`;
  }

  private static dayCell(year: number, month0: number, day: number): CalendarCell {
    const date = new Date(year, month0, day);
    const weekday = date.getDay();
    return { day, iso: DateText.iso(date), weekend: weekday === SATURDAY || weekday === SUNDAY };
  }
}
