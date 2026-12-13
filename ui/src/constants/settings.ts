import type { Currency } from "../types/generated/Currency";
import type { Overtime } from "../types/generated/Overtime";
import type { PayMode } from "../types/generated/PayMode";
import type { Rounding } from "../types/generated/Rounding";
import type { ThemeChoice } from "../types/generated/ThemeChoice";

type Options<T extends string> = { value: T; label: string }[];

export const PAY_MODE_OPTIONS: Options<PayMode> = [
  { value: "monthly", label: "Monthly salary" },
  { value: "hourly", label: "Hourly rate" },
];

export const CURRENCY_OPTIONS: Options<Currency> = [
  { value: "USD", label: "USD $" },
  { value: "EUR", label: "EUR €" },
  { value: "IRT", label: "IRT (Toman)" },
];

export const OVERTIME_OPTIONS: Options<Overtime> = [
  { value: "1", label: "1× normal" },
  { value: "1.25", label: "1.25×" },
  { value: "1.5", label: "1.5×" },
  { value: "2", label: "2×" },
  { value: "0", label: "Not paid" },
];

export const ROUNDING_OPTIONS: Options<Rounding> = [
  { value: "off", label: "Off" },
  { value: "5", label: "5 min" },
  { value: "15", label: "15 min" },
  { value: "30", label: "30 min" },
];

export const THEME_OPTIONS: Options<ThemeChoice> = [
  { value: "system", label: "System" },
  { value: "dark", label: "Dark" },
  { value: "light", label: "Light" },
];

export const SETTINGS_TEXT = {
  title: "Settings",
  payTitle: "Pay",
  payHelp: "Reports and every export use these to work out your salary.",
  paidBy: "I am paid by",
  currency: "Currency",
  requiredHours: "Required hours per month",
  overtime: "Overtime is paid at",
  deduct: "Deduct missing hours when I work less than required",
  rounding: "Round each entry in reports to",
  overridesTitle: "Months with different hours",
  overridesHelp: "These months use their own required hours instead of the default.",
  monthColumn: "Month",
  monthPicker: "Month",
  hoursColumn: "Required hours",
  addMonth: "Add month",
  add: "Add",
  cancel: "Cancel",
  headerTitle: "Report header",
  yourName: "Your name",
  manager: "Manager",
  previewWorked: "Worked / required",
  previewRate: "Effective hourly rate",
  previewTotal: "Salary",
  previewFootnote: "Uses the period picked in Reports.",
  trackingTitle: "Tracking",
  showInTopBar: "Show the running timer in the top bar",
  idleField: "Idle minutes",
  reminderField: "Reminder time",
  longTimerField: "Long timer hours",
  themeTitle: "Theme",
  dataTitle: "Data",
  database: "Database",
  importCsv: "Import from Clockify (CSV)…",
  backup: "Back up (JSON)",
  restore: "Restore from backup (JSON)…",
  loadFailed: "Could not load the settings.",
  retry: "Retry",
  dataNote: "Import reads Clockify's Detailed report CSV and creates missing projects and tags.",
} as const;
