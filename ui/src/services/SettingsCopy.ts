import { PAY_MODE_OPTIONS } from "../constants/settings";
import type { Currency } from "../types/generated/Currency";
import type { PayMode } from "../types/generated/PayMode";

/** The Settings labels that carry a stored value. */
export class SettingsCopy {
  static amountLabel(mode: PayMode, currency: Currency): string {
    return `${PAY_MODE_OPTIONS.find((option) => option.value === mode)?.label} (${currency})`;
  }

  static idleLabel(minutes: string): string {
    return `Ask about idle time after ${minutes} min away`;
  }

  static reminderLabel(time: string): string {
    return `Remind me to start at ${time} on workdays`;
  }

  static longTimerLabel(hours: string): string {
    return `Warn when a timer runs over ${hours} h`;
  }

  static previewTitle(period: string): string {
    return `Preview · ${period}`;
  }

  static overtimeLine(hours: string, factor: string): string {
    return `Overtime ${hours} × ${factor}`;
  }

  static overrideHoursLabel(monthLabel: string): string {
    return `Required hours for ${monthLabel}`;
  }

  static removeMonth(monthLabel: string): string {
    return `Remove ${monthLabel}`;
  }
}
