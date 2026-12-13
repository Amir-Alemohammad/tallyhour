import {
  MOCK_CURRENCY_FORMATS,
  MOCK_OVERTIME,
  MOCK_PAY_LABELS,
  MOCK_PERIOD_SEPARATOR,
  MOCK_AMOUNT_SCALE,
} from "../constants/mock";
import { MINUTES_PER_HOUR, MONTH_SHORT } from "../constants/time";
import { DurationText } from "../services/DurationText";
import type { SalaryPreview } from "../types/generated/SalaryPreview";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { MockEntry, MockFraction } from "../types/mock";
import { MockAmount } from "./MockAmount";
import type { MockDb } from "./MockDb";
import { MockSpan } from "./MockSpan";

/**
 * The salary preview for last month: sanctioned Rust-authoritative duplicate (ruling F12) of
 * `SalaryPreviewService` and the pay rules, only for checking the UI in a browser. It follows the
 * mockup's `payFor`, but in exact integer ratios (BigInt) instead of floating point, and rounds
 * half away from zero to the currency's decimals like `MoneyFormat`.
 */
export class MockPay {
  private static readonly HUNDRED = 100n;
  private static readonly MINUTES = BigInt(MINUTES_PER_HOUR);

  constructor(
    private readonly db: MockDb,
    private readonly now: () => number,
  ) {}

  preview(): SalaryPreview {
    const settings = this.db.settings;
    const today = new Date(this.now());
    const first = new Date(today.getFullYear(), today.getMonth() - 1, 1);
    const last = new Date(today.getFullYear(), today.getMonth(), 0);
    const requiredMinutes = this.requiredHours(first, settings) * MINUTES_PER_HOUR;
    const worked = this.workedMinutes(first, today, settings);
    const overtime = Math.max(0, worked - requiredMinutes);
    const monthly = settings.pay_mode === "monthly";
    const regularMinutes =
      monthly && !settings.deduct_missing ? requiredMinutes : Math.min(worked, requiredMinutes);
    const rate = this.hourlyRate(settings, requiredMinutes);
    const regular = MockPay.times(rate, BigInt(regularMinutes), MockPay.MINUTES);
    const factor = MOCK_OVERTIME[settings.overtime];
    const extra = MockPay.times(
      rate,
      BigInt(overtime) * BigInt(factor.hundredths),
      MockPay.MINUTES * MockPay.HUNDRED,
    );
    const money = (value: MockFraction) => this.money(value, settings);
    return {
      period_label: MockPay.periodLabel(first, last),
      worked: DurationText.hm(worked),
      required: DurationText.hm(requiredMinutes),
      hourly_rate: money(rate),
      regular_label: MockPay.regularLabel(settings),
      regular_pay: money(regular),
      overtime_hours: DurationText.hm(overtime),
      overtime_factor: factor.label,
      overtime_pay: money(extra),
      total: money(MockPay.plus(regular, extra)),
    };
  }

  private requiredHours(month: Date, settings: SettingsForm): number {
    const key = `${month.getFullYear()}-${String(month.getMonth() + 1).padStart(2, "0")}`;
    return this.db.overrides.get(key) ?? Number(settings.required_hours);
  }

  /** Finished entries starting in the month, each rounded to the setting like the reports. */
  private workedMinutes(first: Date, today: Date, settings: SettingsForm): number {
    const startMs = first.getTime();
    const endMs = new Date(today.getFullYear(), today.getMonth(), 1).getTime();
    return this.db
      .finished()
      .filter((e) => e.start_utc_ms >= startMs && e.start_utc_ms < endMs)
      .reduce((sum, e) => sum + MockPay.rounded(e, settings), 0);
  }

  private static rounded(entry: MockEntry, settings: SettingsForm): number {
    const minutes = MockSpan.minutes(entry.start_utc_ms, entry.end_utc_ms!);
    const step = settings.rounding === "off" ? 0 : Number(settings.rounding);
    return step === 0 ? minutes : Math.round(minutes / step) * step;
  }

  /** Pay per hour, in ten-thousandths of the currency over a whole number of hours. */
  private hourlyRate(settings: SettingsForm, requiredMinutes: number): MockFraction {
    const units = MockAmount.units(MockAmount.parse(settings.amount)!);
    if (settings.pay_mode === "hourly") return { num: units, den: 1n };
    const hours = Math.max(1, requiredMinutes / MINUTES_PER_HOUR);
    return { num: units, den: BigInt(hours) };
  }

  private static times(rate: MockFraction, numerator: bigint, denominator: bigint): MockFraction {
    return { num: rate.num * numerator, den: rate.den * denominator };
  }

  private static plus(a: MockFraction, b: MockFraction): MockFraction {
    return { num: a.num * b.den + b.num * a.den, den: a.den * b.den };
  }

  /** Written like `MoneyFormat`: grouped thousands, the currency's symbol and decimals. */
  private money(value: MockFraction, settings: SettingsForm): string {
    const format = MOCK_CURRENCY_FORMATS[settings.currency];
    const scale = 10n ** BigInt(MOCK_AMOUNT_SCALE);
    const minor = 10n ** BigInt(format.decimals);
    const denominator = value.den * scale;
    const rounded = (value.num * minor * 2n + denominator) / (denominator * 2n);
    const whole = (rounded / minor).toString().replace(/\B(?=(\d{3})+$)/g, ",");
    const fraction = format.decimals
      ? `.${(rounded % minor).toString().padStart(format.decimals, "0")}`
      : "";
    return `${format.prefix}${whole}${fraction}${format.suffix}`;
  }

  private static regularLabel(settings: SettingsForm): string {
    if (settings.pay_mode === "hourly") return MOCK_PAY_LABELS.hourly;
    return settings.deduct_missing ? MOCK_PAY_LABELS.monthlyDeduct : MOCK_PAY_LABELS.monthlyFixed;
  }

  /** `Nov 1 – Nov 30, 2026`. */
  private static periodLabel(first: Date, last: Date): string {
    const day = (date: Date) => `${MONTH_SHORT[date.getMonth()]} ${date.getDate()}`;
    return `${day(first)}${MOCK_PERIOD_SEPARATOR}${day(last)}, ${last.getFullYear()}`;
  }
}
