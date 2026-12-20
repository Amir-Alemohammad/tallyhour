import { DUPLICATE_NAME_ERROR_CODE, INVALID_INPUT_ERROR_CODE } from "./errors";
import type { Currency } from "../types/generated/Currency";
import type { PresetKind } from "../types/generated/PresetKind";
import type { ReportFilterInput } from "../types/generated/ReportFilterInput";
import type { Overtime } from "../types/generated/Overtime";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { MockCurrencyFormat, MockFraction, MockSeedProject } from "../types/mock";

/** Seed of the mockup's `seed()`, used by the dev-only `MockBackend`. */
export const MOCK_SEED_PROJECTS: MockSeedProject[] = [
  {
    name: "Platform API",
    color: "#4C8DFF",
    billable: true,
    tag: "backend",
    estimateHours: 400,
    descriptions: [
      "Rate limiter for public API",
      "Payment webhook retries",
      "Pagination for /v2/orders",
      "Webhook signature checks",
      "Fix flaky auth test",
    ],
  },
  {
    name: "Dashboard UI",
    color: "#F28C38",
    billable: true,
    tag: "frontend",
    descriptions: [
      "Report filters panel",
      "Chart tooltip polish",
      "Filter chips component",
      "Dark theme fixes",
    ],
  },
  {
    name: "Billing migration",
    color: "#A77BF3",
    billable: true,
    tag: "backend",
    estimateHours: 200,
    descriptions: ["Invoice export job", "Data model for refunds", "Move old invoices"],
  },
  {
    name: "Meetings",
    color: "#8A949B",
    billable: true,
    tag: "team",
    descriptions: ["Standup + planning", "Sprint review", "1:1 with manager", "Weekly sync"],
  },
  {
    name: "Research",
    color: "#2BB3A3",
    billable: false,
    tag: "reading",
    descriptions: ["Read papers on CRDT sync", "Benchmark notes", "SQLite WAL tuning"],
  },
];

export const MOCK_SEED_TAGS = ["backend", "frontend", "team", "reading", "bugfix"];
/** Enough days that last month is fully seeded whenever the app is opened. */
export const MOCK_SEED_DAYS = 75;
export const MOCK_RANDOM_SEED = 20261213;
/** Cumulative odds of picking each seed project, in `MOCK_SEED_PROJECTS` order. */
export const MOCK_PROJECT_ODDS = [0.4, 0.66, 0.86, 0.94, 1];
export const MOCK_MEETINGS_INDEX = 3;

export const MOCK_RUNNING = {
  description: "Export spec for salary report",
  projectIndex: 0,
  tag: "backend",
  minutesAgo: 84,
};

/** Mirrors of the Rust constants the mock must match. */
export const MOCK_TODAY_PREFIX = "Today · ";
export const MOCK_RANGE_SEPARATOR = " – ";
export const MOCK_MAX_RECENT_DAYS = 3660;
export const MOCK_PROJECT_PALETTE = [
  "#4C8DFF",
  "#F28C38",
  "#A77BF3",
  "#2BB3A3",
  "#E5484D",
  "#E6B422",
  "#3DD68C",
  "#8A949B",
];
export const MOCK_NO_PROJECT_COLOR = "#8A949B";
export const MOCK_ERROR_CODES = {
  notFound: "not_found",
  invalidInput: INVALID_INPUT_ERROR_CODE,
  duplicateName: DUPLICATE_NAME_ERROR_CODE,
  projectHasEntries: "project_has_entries",
} as const;
export const MOCK_INVALID_SPAN = "Check the date and times";
export const MOCK_EMPTY_PROJECT_NAME = "Give the project a name";
export const MOCK_EMPTY_TAG_NAME = "Give the tag a name";
export const MOCK_RUNNING_ENTRY_SPAN = "Stop the timer before changing its times";
/** Shape of a seeded workday, from the mockup's `seed()`. */
export const MOCK_DAY = {
  firstStartMinute: 9 * 60,
  startStepMinutes: 10,
  startSteps: 3,
  baseEntries: 3,
  extraEntryOdds: 0.5,
  meetingFirstOdds: 0.5,
  meetingBaseMinutes: 30,
  meetingStepMinutes: 15,
  meetingSteps: 4,
  workBaseMinutes: 95,
  workStepMinutes: 5,
  workSteps: 22,
  lunchAfterIndex: 1,
  lunchMinutes: 45,
  gapBaseMinutes: 5,
  gapStepMinutes: 5,
  gapSteps: 4,
} as const;

export const MOCK_PROJECT_HAS_ENTRIES = "It has time entries. Archive it instead.";
export const MOCK_INVALID_PROJECT_COLOR = "Pick a color";
export const MOCK_INVALID_PROJECT_ESTIMATE = "Enter the estimate as whole hours, 0 for none";
export const MOCK_MAX_ESTIMATE_HOURS = 100_000;
export const MOCK_FULL_PERCENT = 100;
/** A percent in tenths (`45.5%` is 455 of 1000), and the tenths in one percent. */
export const MOCK_PERCENT_TENTHS = 1000;
export const MOCK_TENTHS = 10;
export const MOCK_HEX_COLOR = /^#[0-9a-fA-F]{6}$/;
export const MOCK_DATABASE_PATH = "~/.local/share/tallyhour/tallyhour.db";

/** The settings the mockup starts with. */
export const MOCK_SEED_SETTINGS: SettingsForm = {
  pay_mode: "monthly",
  currency: "USD",
  amount: "2600",
  required_hours: "145",
  overtime: "1",
  deduct_missing: true,
  rounding: "off",
  your_name: "",
  manager_name: "",
  idle_prompt: true,
  idle_minutes: "10",
  start_reminder: true,
  reminder_time: "09:30",
  long_timer_warning: true,
  long_timer_hours: "10",
  show_in_top_bar: true,
};

/** Mirrors of the Rust settings limits and messages. */
export const MOCK_MIN_REQUIRED_HOURS = 1;
export const MOCK_MAX_REQUIRED_HOURS = 744;
export const MOCK_MIN_TRACKING_VALUE = 1;
export const MOCK_MAX_AMOUNT_UNITS = 1_000_000_000_000n;
export const MOCK_AMOUNT_SCALE = 4;
export const MOCK_SETTINGS_MESSAGES = {
  amountNotNumber: "Enter a number like 2600 or 18.50",
  amountNegative: "Enter an amount of 0 or more",
  amountDecimals: "Use at most 4 decimal places",
  amountTooLarge: "Enter at most 1000000000000",
  requiredHours: "Enter whole hours from 1 to 744",
  idleMinutes: "Enter at least 1 minute",
  longTimerHours: "Enter at least 1 hour",
  reminderTime: "Use a time like 09:30",
} as const;
export const MOCK_OVERRIDE_MONTH = /^\d{4}-(0[1-9]|1[0-2])$/;
export const MOCK_OVERRIDE_PICK_MONTH = "Pick a month";
export const MOCK_OVERRIDE_HOURS = "Enter whole hours from 0 to 744";

/** Salary preview: how each currency is written and what the pay lines are called. */
export const MOCK_CURRENCY_FORMATS: Record<Currency, MockCurrencyFormat> = {
  USD: { prefix: "$", suffix: "", decimals: 2 },
  EUR: { prefix: "€", suffix: "", decimals: 2 },
  IRT: { prefix: "", suffix: " IRT", decimals: 0 },
};
export const MOCK_OVERTIME_SCALE = 100;
/** Overtime multiplier in hundredths, and its label. */
export const MOCK_OVERTIME: Record<Overtime, { hundredths: number; label: string }> = {
  "1": { hundredths: 100, label: "1×" },
  "1.25": { hundredths: 125, label: "1.25×" },
  "1.5": { hundredths: 150, label: "1.5×" },
  "2": { hundredths: 200, label: "2×" },
  "0": { hundredths: 0, label: "unpaid" },
};
export const MOCK_PAY_LABELS = {
  monthlyDeduct: "Salary for hours worked (up to required)",
  monthlyFixed: "Salary for the period",
  hourly: "Regular pay",
} as const;
export const MOCK_PERIOD_SEPARATOR = " – ";

/** The Rust period presets in picker order, with their labels. */
export const MOCK_PRESETS: { kind: PresetKind; label: string }[] = [
  { kind: "today", label: "Today" },
  { kind: "yesterday", label: "Yesterday" },
  { kind: "thisWeek", label: "This week" },
  { kind: "lastWeek", label: "Last week" },
  { kind: "thisMonth", label: "This month" },
  { kind: "lastMonth", label: "Last month" },
  { kind: "last30Days", label: "Last 30 days" },
  { kind: "thisYear", label: "This year" },
  { kind: "lastYear", label: "Last year" },
];
export const MOCK_LAST_DAYS_LENGTH = 30;
export const MOCK_INVALID_PERIOD = "Pick a valid period";
export const MOCK_ANY_FILTER: ReportFilterInput = {
  project_id: null,
  tag_id: null,
  billable: "any",
};

/** Mirrors of the Rust chart rules and report wording. */
export const MOCK_CHART = {
  dailyMaxDays: 62,
  minMaxMinutes: 60,
  maxTicks: 5,
  tickGaps: 4,
  titleDaily: "Hours per day",
  titleMonthly: "Hours per month",
} as const;
export const MOCK_CHART_HEADROOM: MockFraction = { num: 13n, den: 10n };
export const MOCK_REPORT_TEXT = {
  noTag: "(no tag)",
  noDescription: "(no description)",
  noProjectKey: "-",
  tagSeparator: ", ",
  subtitleSeparator: " · ",
  entrySingular: "entry",
  entryPlural: "entries",
  signExtra: "+",
  signMissing: "−",
  labelExtra: "Extra hours",
  labelMissing: "Missing hours",
  notPaid: "Not paid",
  paidAt: "Paid at ",
  deducted: "Deducted from salary",
  notDeducted: "Not deducted",
  salaryHourly: "Hourly rate × hours",
  salaryOvertimeAt: "Monthly salary, overtime at ",
  salaryOvertimeUnpaid: "Monthly salary, overtime not paid",
  requiredDefault: "default",
  requiredOverridden: "set for this month",
  requiredSpread: "a month, spread over working days",
  requiredDiffer: "Months differ; spread over working days",
  rangeSeparator: "–",
} as const;

/** The mock CSV's columns after the group column, named so the preview picks them by name. */
const MOCK_EXPORT_COLUMNS = {
  entries: "Entries",
  hours: "Hours",
  decimal: "Decimal hours",
  share: "Share",
} as const;

export const MOCK_EXPORT = {
  downloads: "~/Downloads/",
  detailLimit: 10000,
  previewEntries: 14,
  previewLines: 60,
  truncated: "…",
  columns: MOCK_EXPORT_COLUMNS,
  csvColumns: [
    MOCK_EXPORT_COLUMNS.entries,
    MOCK_EXPORT_COLUMNS.hours,
    MOCK_EXPORT_COLUMNS.decimal,
    MOCK_EXPORT_COLUMNS.share,
  ],
  entryColumns: ["Date", "Description", "Project", "Duration"],
  statementColumns: ["Item", "Value"],
  weekColumns: ["Week", "Hours"],
  weekTotalLabel: "Total",
  /** More weeks than this print as a table, not a chart. */
  chartMaxBars: 13,
  chartTitle: "Hours by week",
  sectionTitles: { hours: "Hours", pay: "Pay" },
  signature: ["Employee signature", "Manager approval"],
  schema: 1,
  jsonIndent: 2,
  salaryReport: "salary-statement",
  sheets: { summary: "Summary", entries: "Entries" },
  titles: {
    salary: "Salary statement",
    summary: "Summary report",
    detailed: "Detailed report",
    weekly: "Weekly report",
  },
  locked: { salary: "salary", summary: "groups", detailed: "entries", weekly: null },
  statementLabels: {
    required: "Required hours",
    worked: "Worked hours",
    rate: "Effective hourly rate",
    due: "Salary due",
  },
} as const;

/** Mirrors of the Rust calendar constants the mock must match. */
export const MOCK_CALENDAR = {
  firstHour: 7,
  endHour: 20,
  minBlockMinutes: 30,
  runningPrefix: "running · ",
  runningEnd: "now",
  timeSeparator: "–",
} as const;

/** Mirrors the Rust `IDLE_PROMPT_STALE` message. */
export const MOCK_IDLE_STALE = "The timer changed since you were away, so nothing was removed";

/** Mirrors of the Rust import copy, and the fixed sample the mock imports in place of a file. */
export const MOCK_IMPORT = {
  fileName: "clockify-detailed-report.csv",
  orderSample: "03/04/2026",
  zoneName: "UTC",
  clockStyle: "12-hour",
  project: "Clockify import",
  tag: "imported",
  /** The last three weekdays, newest first: a start hour, a length and a description each. */
  entries: [
    { startMinute: 9 * 60, minutes: 90, description: "Quarterly planning notes" },
    { startMinute: 10 * 60 + 30, minutes: 60, description: "Vendor call follow-up" },
    { startMinute: 13 * 60, minutes: 135, description: "Invoice reconciliation" },
  ],
  formats: {
    day_first: "DD/MM/YYYY",
    month_first: "MM/DD/YYYY",
    year_first: "YYYY-MM-DD",
  },
  figures: {
    format: "Format",
    rows: "Rows in the file",
    dates: "Dates",
    newEntries: "New entries",
    existing: "Already in Tallyhour",
    skipped: "Skipped",
    newProjects: "New projects",
    newTags: "New tags",
  },
  button: "Import",
  nothingNew: "Nothing new to import",
  pickOrderFirst: "Pick the date order first",
  doneMessage: { prefix: "Imported ", source: " from Clockify" },
  nouns: {
    entry: ["entry", "entries"],
    project: ["new project", "new projects"],
    tag: ["new tag", "new tags"],
  },
  subtitleSeparator: " · ",
} as const;

/** Mirrors of the Rust backup and restore copy. */
export const MOCK_RESTORE = {
  backupPrefix: "tallyhour-backup-",
  backupExtension: ".json",
  safetyPrefix: "tallyhour-before-restore-",
  safetyExtension: ".db",
  figures: {
    made: "Backup made",
    entries: "Entries",
    projects: "Projects",
    tags: "Tags",
    overrides: "Months with different hours",
    dates: "Dates",
    running: "Running timer",
  },
  yes: "Yes",
  no: "No",
  warning: {
    prefix: "Restoring replaces all data in Tallyhour, including ",
    suffix: " now. The current database is copied next to it first.",
  },
  donePrefix: "Backup restored. The old data was saved as ",
} as const;

export const MOCK_SYSTEM_ZONE = "Europe/Madrid";
/** The zones the mock's picker offers, after the System entry. */
export const MOCK_ZONES: readonly string[] = [
  "Europe/Madrid",
  "Asia/Tehran",
  "Europe/Berlin",
  "America/Los_Angeles",
  "UTC",
];

/** A clock-style duration as the mock backend formats it: optional sign, hours, `:`, two-digit minutes. */
export const MOCK_CLOCK_DURATION = /^([+−-]?)(\d+):(\d{2})$/;
