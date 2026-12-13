import {
  MOCK_INVALID_PERIOD,
  MOCK_LAST_DAYS_LENGTH,
  MOCK_PERIOD_SEPARATOR,
  MOCK_PRESETS,
} from "../constants/mock";
import { DAYS_PER_WEEK, MONTH_SHORT } from "../constants/time";
import { DateText } from "../services/DateText";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { PeriodView } from "../types/generated/PeriodView";
import type { PresetKind } from "../types/generated/PresetKind";
import type { PresetView } from "../types/generated/PresetView";
import type { MockPeriod } from "../types/mock";
import { MockCalendar } from "./MockCalendar";
import { MockError } from "./MockError";

/**
 * The period picker's presets, shifting and labels: sanctioned Rust-authoritative duplicate
 * (ruling F12) of `PeriodService`, `PeriodPresets` and `Period`, only for the dev mock.
 */
export class MockPeriods {
  constructor(private readonly now: () => number) {}

  presets(): PresetView[] {
    return MOCK_PRESETS.map(({ kind, label }) => ({
      kind,
      label,
      period: MockPeriods.view(this.resolve(kind)),
    }));
  }

  /** Moves the period by its own length; `direction` counts only by its sign. */
  shift(input: PeriodInput, direction: number): PeriodView {
    const period = MockPeriods.parse(input);
    return MockPeriods.view(MockPeriods.moved(period, Math.sign(direction)));
  }

  resolve(kind: PresetKind): MockPeriod {
    const today = DateText.addDays(new Date(this.now()), 0);
    const month = (offset: number) =>
      MockCalendar.monthPeriod({ year: today.getFullYear(), month0: today.getMonth() + offset });
    const year = (y: number) => ({ start: new Date(y, 0, 1), end: new Date(y, 11, 31) });
    switch (kind) {
      case "today":
        return { start: today, end: today };
      case "yesterday":
        return MockPeriods.day(DateText.addDays(today, -1));
      case "thisWeek":
        return MockPeriods.week(today);
      case "lastWeek":
        return MockPeriods.week(DateText.addDays(today, -DAYS_PER_WEEK));
      case "thisMonth":
        return month(0);
      case "lastMonth":
        return month(-1);
      case "last30Days":
        return { start: DateText.addDays(today, 1 - MOCK_LAST_DAYS_LENGTH), end: today };
      case "thisYear":
        return year(today.getFullYear());
      case "lastYear":
        return year(today.getFullYear() - 1);
    }
  }

  static parse(input: PeriodInput): MockPeriod {
    const start = DateText.parse(input.start);
    const end = DateText.parse(input.end);
    if (start === null || end === null || end < start) throw MockError.invalid(MOCK_INVALID_PERIOD);
    return { start, end };
  }

  static view(period: MockPeriod): PeriodView {
    return {
      start: DateText.iso(period.start),
      end: DateText.iso(period.end),
      label: MockPeriods.label(period.start, period.end),
    };
  }

  /** `Nov 1 – Nov 30, 2026`; across years `Dec 1, 2026 – Jan 31, 2027`. */
  static label(start: Date, end: Date): string {
    if (start.getTime() === end.getTime()) return DateText.full(start);
    const first =
      start.getFullYear() === end.getFullYear()
        ? `${MONTH_SHORT[start.getMonth()]} ${start.getDate()}`
        : DateText.full(start);
    return `${first}${MOCK_PERIOD_SEPARATOR}${DateText.full(end)}`;
  }

  /** Monday to Sunday of the week holding `date`. */
  static week(date: Date): MockPeriod {
    const monday = MockCalendar.mondayOf(date);
    return { start: monday, end: DateText.addDays(monday, DAYS_PER_WEEK - 1) };
  }

  private static day(date: Date): MockPeriod {
    return { start: date, end: date };
  }

  private static isWholeMonths(period: MockPeriod): boolean {
    const lastDay = new Date(period.end.getFullYear(), period.end.getMonth() + 1, 0).getDate();
    return period.start.getDate() === 1 && period.end.getDate() === lastDay;
  }

  /** Whole months move by their month count, anything else by its length in days. */
  private static moved(period: MockPeriod, direction: number): MockPeriod {
    if (MockPeriods.isWholeMonths(period)) {
      const step = MockCalendar.months(period).length * direction;
      const { start, end } = period;
      return {
        start: new Date(start.getFullYear(), start.getMonth() + step, 1),
        end: new Date(end.getFullYear(), end.getMonth() + step + 1, 0),
      };
    }
    const step = MockCalendar.days(period) * direction;
    return { start: DateText.addDays(period.start, step), end: DateText.addDays(period.end, step) };
  }
}
