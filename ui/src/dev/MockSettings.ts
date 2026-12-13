import {
  MOCK_DATABASE_PATH,
  MOCK_MAX_AMOUNT_UNITS,
  MOCK_AMOUNT_SCALE,
  MOCK_MAX_REQUIRED_HOURS,
  MOCK_MIN_REQUIRED_HOURS,
  MOCK_MIN_TRACKING_VALUE,
  MOCK_SETTINGS_MESSAGES,
} from "../constants/mock";
import type { FieldError } from "../types/generated/FieldError";
import type { SettingsField } from "../types/generated/SettingsField";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { SettingsSaveResult } from "../types/generated/SettingsSaveResult";
import { MockAmount } from "./MockAmount";
import type { MockDb } from "./MockDb";

/**
 * The settings form commands: sanctioned Rust-authoritative duplicate (ruling F12) of
 * `SettingsFormParser` and `Settings::check`. It mirrors the amount, required-hours, tracking
 * and reminder checks with the Rust messages; everything else is accepted as it is.
 */
export class MockSettings {
  private static readonly REMINDER = /^([01]\d|2[0-3]):[0-5]\d$/;

  constructor(private readonly db: MockDb) {}

  form(): SettingsForm {
    return { ...this.db.settings };
  }

  /** Stores the form, or answers with the stored form and the first refused field. */
  save(form: SettingsForm): SettingsSaveResult {
    const error = MockSettings.firstError(form);
    if (error === null) this.db.settings = MockSettings.stored(form);
    return { form: this.form(), error };
  }

  databasePath(): string {
    return MOCK_DATABASE_PATH;
  }

  private static stored(form: SettingsForm): SettingsForm {
    const amount = MockAmount.parse(form.amount)!;
    return {
      ...form,
      amount: MockAmount.text(amount),
      required_hours: String(Number(form.required_hours.trim())),
      idle_minutes: String(Number(form.idle_minutes.trim())),
      long_timer_hours: String(Number(form.long_timer_hours.trim())),
      reminder_time: form.reminder_time.trim(),
      your_name: form.your_name.trim(),
      manager_name: form.manager_name.trim(),
    };
  }

  /** Reading problems first (form order), then the range checks, like the Rust parser. */
  private static firstError(form: SettingsForm): FieldError | null {
    return MockSettings.readingError(form) ?? MockSettings.rangeError(form);
  }

  private static readingError(form: SettingsForm): FieldError | null {
    const issues: [boolean, SettingsField, string][] = [
      [MockAmount.parse(form.amount) === null, "amount", MOCK_SETTINGS_MESSAGES.amountNotNumber],
      [
        !MockSettings.isWhole(form.required_hours),
        "required_hours",
        MOCK_SETTINGS_MESSAGES.requiredHours,
      ],
      [
        !MockSettings.isWhole(form.idle_minutes),
        "idle_minutes",
        MOCK_SETTINGS_MESSAGES.idleMinutes,
      ],
      [
        !MockSettings.REMINDER.test(form.reminder_time.trim()),
        "reminder_time",
        MOCK_SETTINGS_MESSAGES.reminderTime,
      ],
      [
        !MockSettings.isWhole(form.long_timer_hours),
        "long_timer_hours",
        MOCK_SETTINGS_MESSAGES.longTimerHours,
      ],
    ];
    return MockSettings.firstOf(issues);
  }

  private static rangeError(form: SettingsForm): FieldError | null {
    const amount = MockAmount.parse(form.amount)!;
    const requiredHours = Number(form.required_hours.trim());
    const issues: [boolean, SettingsField, string][] = [
      [
        amount.negative && MockAmount.units(amount) !== 0n,
        "amount",
        MOCK_SETTINGS_MESSAGES.amountNegative,
      ],
      [amount.fraction.length > MOCK_AMOUNT_SCALE, "amount", MOCK_SETTINGS_MESSAGES.amountDecimals],
      [
        MockAmount.units(amount) > MOCK_MAX_AMOUNT_UNITS * 10n ** BigInt(MOCK_AMOUNT_SCALE),
        "amount",
        MOCK_SETTINGS_MESSAGES.amountTooLarge,
      ],
      [
        requiredHours < MOCK_MIN_REQUIRED_HOURS || requiredHours > MOCK_MAX_REQUIRED_HOURS,
        "required_hours",
        MOCK_SETTINGS_MESSAGES.requiredHours,
      ],
      [
        Number(form.idle_minutes.trim()) < MOCK_MIN_TRACKING_VALUE,
        "idle_minutes",
        MOCK_SETTINGS_MESSAGES.idleMinutes,
      ],
      [
        Number(form.long_timer_hours.trim()) < MOCK_MIN_TRACKING_VALUE,
        "long_timer_hours",
        MOCK_SETTINGS_MESSAGES.longTimerHours,
      ],
    ];
    return MockSettings.firstOf(issues);
  }

  private static firstOf(issues: [boolean, SettingsField, string][]): FieldError | null {
    const found = issues.find(([failed]) => failed);
    return found ? { field: found[1], message: found[2] } : null;
  }

  private static isWhole(text: string): boolean {
    return /^\d+$/.test(text.trim());
  }
}
