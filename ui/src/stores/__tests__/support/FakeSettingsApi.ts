import { vi } from "vitest";
import type { SettingsApi } from "../../../types/api";
import type { SalaryPreview } from "../../../types/generated/SalaryPreview";
import type { SettingsForm } from "../../../types/generated/SettingsForm";

/** Echoes the saved form back; refuses an amount with a comma and 0 idle minutes. */
export class FakeSettingsApi implements SettingsApi {
  getSettings = vi.fn<SettingsApi["getSettings"]>().mockResolvedValue(FakeSettingsApi.form());
  saveSettings = vi.fn<SettingsApi["saveSettings"]>().mockImplementation(async (form) => {
    if (form.amount.includes(",")) {
      return {
        form: FakeSettingsApi.form(),
        error: { field: "amount", message: "Enter a number like 2600 or 18.50" },
      };
    }
    if (form.idle_minutes === "0") {
      return {
        form: FakeSettingsApi.form(),
        error: { field: "idle_minutes", message: "Enter at least 1 minute" },
      };
    }
    return { form, error: null };
  });
  salaryPreview = vi
    .fn<SettingsApi["salaryPreview"]>()
    .mockResolvedValue(FakeSettingsApi.preview());
  databasePath = vi.fn<SettingsApi["databasePath"]>().mockResolvedValue("/data/tallyhour.db");

  static form(patch: Partial<SettingsForm> = {}): SettingsForm {
    return {
      pay_mode: "monthly",
      currency: "USD",
      amount: "2600",
      required_hours: "160",
      overtime: "1.5",
      deduct_missing: true,
      rounding: "off",
      your_name: "",
      manager_name: "",
      idle_prompt: true,
      idle_minutes: "10",
      start_reminder: false,
      reminder_time: "09:30",
      long_timer_warning: true,
      long_timer_hours: "8",
      show_in_top_bar: true,
      ...patch,
    };
  }

  static preview(): SalaryPreview {
    return {
      period_label: "Nov 2026",
      worked: "150:00",
      required: "160:00",
      hourly_rate: "16.25",
      regular_label: "Salary for hours worked (up to required)",
      regular_pay: "2437.50",
      overtime_hours: "0:00",
      overtime_factor: "1.5×",
      overtime_pay: "0.00",
      total: "2437.50",
    };
  }
}
