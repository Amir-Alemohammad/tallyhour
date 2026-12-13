import { MINUTES_PER_HOUR } from "../constants/time";
import { MonthText } from "../services/MonthText";
import type { YearMonthParts } from "../types/calendar";
import type { MockFraction, MockPeriod } from "../types/mock";
import { MockCalendar } from "./MockCalendar";
import { MockFractions } from "./MockFractions";
import type { MockDb } from "./MockDb";

/**
 * Required working time: the default monthly hours with per-month overrides, spread over
 * weekdays. Sanctioned Rust-authoritative duplicate (ruling F12) of the core `RequiredHours`.
 */
export class MockRequired {
  constructor(private readonly db: MockDb) {}

  defaultHours(): number {
    return Number(this.db.settings.required_hours);
  }

  hours(month: YearMonthParts): number {
    return this.db.overrides.get(MonthText.format(month)) ?? this.defaultHours();
  }

  hasOverride(month: YearMonthParts): boolean {
    return this.db.overrides.has(MonthText.format(month));
  }

  /** Exact required minutes: each month's share by the weekdays inside the period. */
  minutes(period: MockPeriod): MockFraction {
    return MockCalendar.months(period).reduce(
      (total, month) =>
        MockFractions.plus(total, this.share(month, MockCalendar.weekdaysIn(period, month))),
      MockFractions.of(0),
    );
  }

  dayTarget(date: Date): MockFraction {
    if (!MockCalendar.isWeekday(date)) return MockFractions.of(0);
    return this.share({ year: date.getFullYear(), month0: date.getMonth() }, 1);
  }

  private share(month: YearMonthParts, weekdays: number): MockFraction {
    const monthWeekdays = MockCalendar.weekdaysInMonth(month);
    if (monthWeekdays === 0) return MockFractions.of(0);
    const minutes = BigInt(this.hours(month) * MINUTES_PER_HOUR);
    return { num: minutes * BigInt(weekdays), den: BigInt(monthWeekdays) };
  }
}
