import type { FormatOption, KindOption } from "../types/export";
import type { ExportFormat } from "../types/generated/ExportFormat";
import type { ExportOptionKey } from "../types/generated/ExportOptionKey";
import type { ExportOptions } from "../types/generated/ExportOptions";
import type { ReportKind } from "../types/generated/ReportKind";

export const FORMAT_OPTIONS: FormatOption[] = [
  { value: "pdf", label: "PDF" },
  { value: "xlsx", label: "Excel" },
  { value: "csv", label: "CSV" },
  { value: "json", label: "JSON" },
];

export const KIND_OPTIONS: KindOption[] = [
  { value: "salary", label: "Salary statement" },
  { value: "summary", label: "Summary" },
  { value: "detailed", label: "Detailed" },
  { value: "weekly", label: "Weekly" },
];

/** The option checkboxes in dialog order. */
export const OPTION_KEYS: ExportOptionKey[] = ["salary", "groups", "entries", "signature"];

export const DEFAULT_FORMAT: ExportFormat = "pdf";
export const DEFAULT_KIND: ReportKind = "salary";
export const DEFAULT_EXPORT_OPTIONS: ExportOptions = {
  salary: true,
  groups: true,
  entries: false,
  signature: true,
};

export const EXPORT_TEXT = {
  title: "Export report",
  close: "Close",
  formatLabel: "Format",
  kindLabel: "Report",
  periodLabel: "Period",
  change: "Change",
  salaryOption: "Salary summary (required, worked, extra hours)",
  groupsOption: (noun: string) => `Hours by ${noun}`,
  entriesOption: "Every time entry",
  signatureOption: "Signature lines (PDF)",
  filtersLine: "Uses the filters set in Reports. File:",
  /** Plan copy: the mockup says `Save PDF` for the PDF; all four formats read `Download {format}`. */
  download: (formatLabel: string) => `Download ${formatLabel}`,
} as const;

/** The dash inside a week label; the preview chart lets the label wrap after it. Mirrors `LABEL_RANGE_SEPARATOR` in tallyhour-core. */
export const WEEK_RANGE_SEPARATOR = "–";
