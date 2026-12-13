import type { GroupBy } from "../types/generated/GroupBy";
import type { PresetKind } from "../types/generated/PresetKind";
import type { ReportFilterInput } from "../types/generated/ReportFilterInput";
import type {
  BillableOption,
  GroupByOption,
  PresetChoice,
  ReportTab,
  ReportTabOption,
} from "../types/reports";

export const DETAIL_PAGE_SIZE = 50;
export const DEFAULT_PRESET: PresetKind = "lastMonth";
export const EMPTY_FILTER: ReportFilterInput = { project_id: null, tag_id: null, billable: "any" };
export const DEFAULT_GROUP_BY: GroupBy = "project";
export const DEFAULT_TAB: ReportTab = "summary";
export const SPLIT_TOP = 6;

export const REPORTS_TEXT = {
  title: "Reports",
  tabsAria: "Report type",
  previousPeriod: "Previous period",
  nextPeriod: "Next period",
  export: "Export",
  pickPeriod: "Pick a period",
  invalidPeriod: "Pick a valid period",
  filterProject: "Filter by project",
  filterTag: "Filter by tag",
  filterBillable: "Filter by billable",
  groupByAria: "Group by",
  groupByPrefix: "Group by",
  allProjects: "All projects",
  allTags: "All tags",
  clearFilters: "Clear filters",
  empty: "No time entries match this period and these filters.",
  total: "Total",
  fullShare: "100%",
  showMore: `Show ${DETAIL_PAGE_SIZE} more`,
  editEntry: "Edit entry",
  deleteEntry: "Delete entry",
  kpiWorked: "Worked",
  kpiRequired: "Required",
  kpiSalary: "Salary for this period",
  edit: "Edit",
  save: "Save",
  cancel: "Cancel",
  useDefault: "Use default",
} as const;

export const REPORT_TAB_OPTIONS: ReportTabOption[] = [
  { value: "summary", label: "Summary" },
  { value: "detailed", label: "Detailed" },
  { value: "weekly", label: "Weekly" },
];

export const BILLABLE_OPTIONS: BillableOption[] = [
  { value: "any", label: "Billable and not", short: "Any billing" },
  { value: "yes", label: "Billable only", short: "Billable" },
  { value: "no", label: "Non-billable only", short: "Non-billable" },
];

export const GROUP_BY_OPTIONS: GroupByOption[] = [
  { value: "project", label: "Project" },
  { value: "tag", label: "Tag" },
  { value: "day", label: "Day" },
  { value: "description", label: "Description" },
];

export const PRESET_LABELS: Record<PresetChoice, string> = {
  today: "Today",
  yesterday: "Yesterday",
  thisWeek: "This week",
  lastWeek: "Last week",
  thisMonth: "This month",
  lastMonth: "Last month",
  last30Days: "Last 30 days",
  thisYear: "This year",
  lastYear: "Last year",
  custom: "Custom range",
};

export const RANGE_TEXT = {
  openEnd: "—",
  pickEnd: "Now click the end date",
  oneDay: "1 day selected",
  days: (count: number) => `${count} days selected`,
  from: "From",
  to: "To",
  previousMonth: "Previous month",
  nextMonth: "Next month",
  cancel: "Cancel",
  apply: "Apply",
} as const;

export const REPORTS_COPY = {
  groupTitle: (label: string) => `By ${label.toLowerCase()}`,
  valueNote: (rate: string) =>
    `Value = hours × effective hourly rate (${rate}/h). Salary also counts overtime at the overtime rate, from Settings › Pay.`,
  targetNote: (target: string) => `dashed line = target ${target}`,
  editRequired: (monthLabel: string) => `Edit required hours for ${monthLabel}`,
  requiredField: (monthLabel: string) => `Required hours for ${monthLabel}`,
} as const;

export const GROUP_TABLE_COLUMNS = [
  { label: "Entries", width: "20%", align: "left" },
  { label: "Hours", width: "13%", align: "right" },
  { label: "Share", width: "11%", align: "right" },
  { label: "Value", width: "16%", align: "right" },
] as const;
export const GROUP_COLUMN_WIDTH = "40%";

export const DETAIL_TABLE_COLUMNS = [
  { label: "Date", width: "12%", align: "left" },
  { label: "Description", width: "26%", align: "left" },
  { label: "Project", width: "19%", align: "left" },
  { label: "Tags", width: "11%", align: "left" },
  { label: "Time", width: "13%", align: "left" },
  { label: "Duration", width: "8%", align: "right" },
  { label: "Actions", width: "11%", align: "right" },
] as const;
export const WEEKLY_GROUP_WIDTH = "26%";
export const WEEKLY_TOTAL_WIDTH = "11%";
