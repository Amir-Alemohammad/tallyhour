import {
  MOCK_ANY_FILTER,
  MOCK_OVERTIME,
  MOCK_OVERTIME_SCALE,
  MOCK_PAY_LABELS,
} from "../constants/mock";
import { MINUTES_PER_HOUR } from "../constants/time";
import { DurationText } from "../services/DurationText";
import type { SalaryPreview } from "../types/generated/SalaryPreview";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { MockFraction, MockPeriod, MockSettlement } from "../types/mock";
import { MockAmount } from "./MockAmount";
import type { MockDb } from "./MockDb";
import { MockFractions } from "./MockFractions";
import type { MockMoney } from "./MockMoney";
import { MockCalendar } from "./MockCalendar";
import { MockPeriods } from "./MockPeriods";
import type { MockRequired } from "./MockRequired";
import { MockReportRows } from "./MockReportRows";

/**
 * The pay rules and the salary preview: sanctioned Rust-authoritative duplicate (ruling F12) of
 * `PayCalculator` and `SalaryPreviewService`, only for checking the UI in a browser. It follows
 * the mockup's `payFor`, but in exact integer ratios (BigInt) instead of floating point, and
 * rounds half away from zero to the currency's decimals like `MoneyFormat`. A period is settled
 * once: required time and salary are spread over its weekdays, month by month.
 */
export class MockPay {
  private static readonly MINUTES = MockFractions.of(MINUTES_PER_HOUR);
  private static readonly OVERTIME_SCALE = MockFractions.of(MOCK_OVERTIME_SCALE);

  constructor(
    private readonly db: MockDb,
    private readonly periods: MockPeriods,
    private readonly rows: MockReportRows,
    private readonly required: MockRequired,
    private readonly money: MockMoney,
  ) {}

  /** The statement of the period; no period means last month, the default Reports period. */
  preview(input: PeriodInput | null): SalaryPreview {
    const period = input === null ? this.periods.resolve("lastMonth") : MockPeriods.parse(input);
    const settings = this.db.settings;
    const worked = MockReportRows.total(this.rows.rows(period, MOCK_ANY_FILTER));
    const pay = this.settle(period, worked);
    return {
      period_label: MockPeriods.label(period.start, period.end),
      worked: DurationText.hm(worked),
      required: DurationText.hm(MockFractions.rounded(pay.required)),
      hourly_rate: this.money.text(pay.hourlyRate),
      regular_label: MockPay.regularLabel(settings),
      regular_pay: this.money.text(pay.regular),
      overtime_hours: DurationText.hm(MockFractions.rounded(pay.overtime)),
      overtime_factor: MOCK_OVERTIME[settings.overtime].label,
      overtime_pay: this.money.text(pay.overtimePay),
      total: this.money.text(pay.total),
    };
  }

  /** The pay statement for `workedMinutes` against the period's required time and salary. */
  settle(period: MockPeriod, workedMinutes: number): MockSettlement {
    const settings = this.db.settings;
    const required = this.required.minutes(period);
    const salary = this.salary(period);
    const minuteRate = this.minuteRate(salary, required);
    const worked = MockFractions.of(workedMinutes);
    const difference = MockFractions.minus(worked, required);
    const overtime = MockFractions.max(difference, MockFractions.of(0));
    const regular = this.regular(salary, minuteRate, required, worked);
    const factor = MockFractions.over(
      MockFractions.of(MOCK_OVERTIME[settings.overtime].hundredths),
      MockPay.OVERTIME_SCALE,
    );
    const overtimePay = MockFractions.times(MockFractions.times(minuteRate, overtime), factor);
    return {
      required,
      difference,
      overtime,
      minuteRate,
      hourlyRate: MockFractions.times(minuteRate, MockPay.MINUTES),
      regular,
      overtimePay,
      total: MockFractions.plus(regular, overtimePay),
    };
  }

  /** The worth of `minutes` at the period's exact rate. */
  value(pay: MockSettlement, minutes: number): MockFraction {
    return MockFractions.times(pay.minuteRate, MockFractions.of(minutes));
  }

  /** Monthly mode: each month's amount scaled by the weekdays inside the period; else none. */
  private salary(period: MockPeriod): MockFraction {
    const settings = this.db.settings;
    if (settings.pay_mode === "hourly") return MockFractions.of(0);
    const amount = MockFractions.of(MockAmount.units(MockAmount.parse(settings.amount)!));
    return MockCalendar.months(period).reduce((total, month) => {
      const weekdays = MockFractions.of(MockCalendar.weekdaysIn(period, month));
      const monthWeekdays = MockFractions.of(MockCalendar.weekdaysInMonth(month));
      return MockFractions.plus(
        total,
        MockFractions.over(MockFractions.times(amount, weekdays), monthWeekdays),
      );
    }, MockFractions.of(0));
  }

  /** Pay per minute; a monthly period with no required time falls back to the default hours. */
  private minuteRate(salary: MockFraction, required: MockFraction): MockFraction {
    const settings = this.db.settings;
    const amount = MockFractions.of(MockAmount.units(MockAmount.parse(settings.amount)!));
    if (settings.pay_mode === "hourly") return MockFractions.over(amount, MockPay.MINUTES);
    if (!MockFractions.isZero(required)) return MockFractions.over(salary, required);
    const defaultMinutes = MockFractions.times(
      MockFractions.of(this.required.defaultHours()),
      MockPay.MINUTES,
    );
    return MockFractions.over(amount, defaultMinutes);
  }

  /** Hourly pays worked minutes up to the required time; monthly pays the salary less the missing. */
  private regular(
    salary: MockFraction,
    minuteRate: MockFraction,
    required: MockFraction,
    worked: MockFraction,
  ): MockFraction {
    const settings = this.db.settings;
    if (settings.pay_mode === "hourly") {
      return MockFractions.times(minuteRate, MockFractions.min(worked, required));
    }
    if (!settings.deduct_missing) return salary;
    const missing = MockFractions.max(MockFractions.minus(required, worked), MockFractions.of(0));
    return MockFractions.minus(salary, MockFractions.times(minuteRate, missing));
  }

  private static regularLabel(settings: SettingsForm): string {
    if (settings.pay_mode === "hourly") return MOCK_PAY_LABELS.hourly;
    return settings.deduct_missing ? MOCK_PAY_LABELS.monthlyDeduct : MOCK_PAY_LABELS.monthlyFixed;
  }
}
