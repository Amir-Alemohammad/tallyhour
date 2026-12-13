import { DAYS_PER_WEEK, MS_PER_DAY, SATURDAY, SUNDAY } from "../constants/time";
import { DateText } from "../services/DateText";
import type { YearMonthParts } from "../types/calendar";
import type { MockPeriod } from "../types/mock";

/**
 * Weekday and month arithmetic over local dates. Sanctioned Rust-authoritative duplicate
 * (ruling F12) of the core `WorkCalendar` and `Period`, only for the dev mock.
 */
export class MockCalendar {
  static isWeekday(date: Date): boolean {
    return date.getDay() !== SATURDAY && date.getDay() !== SUNDAY;
  }

  static mondayOf(date: Date): Date {
    return DateText.addDays(date, -((date.getDay() + DAYS_PER_WEEK - 1) % DAYS_PER_WEEK));
  }

  static days(period: MockPeriod): number {
    return Math.round((period.end.getTime() - period.start.getTime()) / MS_PER_DAY) + 1;
  }

  static eachDay(period: MockPeriod): Date[] {
    return Array.from({ length: MockCalendar.days(period) }, (_, i) =>
      DateText.addDays(period.start, i),
    );
  }

  static weekdays(period: MockPeriod): number {
    return MockCalendar.eachDay(period).filter(MockCalendar.isWeekday).length;
  }

  static monthPeriod({ year, month0 }: YearMonthParts): MockPeriod {
    return { start: new Date(year, month0, 1), end: new Date(year, month0 + 1, 0) };
  }

  static weekdaysInMonth(month: YearMonthParts): number {
    return MockCalendar.weekdays(MockCalendar.monthPeriod(month));
  }

  /** Every calendar month the period touches, in order. */
  static months(period: MockPeriod): YearMonthParts[] {
    const first = period.start.getFullYear() * 12 + period.start.getMonth();
    const last = period.end.getFullYear() * 12 + period.end.getMonth();
    return Array.from({ length: last - first + 1 }, (_, i) => ({
      year: Math.floor((first + i) / 12),
      month0: (first + i) % 12,
    }));
  }

  /** The part of the period inside the month, or `null` when they do not overlap. */
  static within(period: MockPeriod, month: YearMonthParts): MockPeriod | null {
    const whole = MockCalendar.monthPeriod(month);
    const start = period.start > whole.start ? period.start : whole.start;
    const end = period.end < whole.end ? period.end : whole.end;
    return start <= end ? { start, end } : null;
  }

  static weekdaysIn(period: MockPeriod, month: YearMonthParts): number {
    const part = MockCalendar.within(period, month);
    return part === null ? 0 : MockCalendar.weekdays(part);
  }
}
