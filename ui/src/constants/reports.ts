import type { BillableChoice } from "../types/generated/BillableChoice";
import type { GroupBy } from "../types/generated/GroupBy";
import type { PresetKind } from "../types/generated/PresetKind";
import type { ReportFilterInput } from "../types/generated/ReportFilterInput";
import type { PresetChoice, ReportTab } from "../types/reports";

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
  exportSoon: "Export comes in the next version.",
  pickPeriod: "Pick a period",
  customRange: "Custom range",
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
  noDescription: "(no description)",
  showMore: `Show ${DETAIL_PAGE_SIZE} more`,
} as const;

export const REPORT_TAB_OPTIONS: { value: ReportTab; label: string }[] = [
  { value: "summary", label: "Summary" },
  { value: "detailed", label: "Detailed" },
  { value: "weekly", label: "Weekly" },
];

export const BILLABLE_OPTIONS: { value: BillableChoice; label: string; short: string }[] = [
  { value: "any", label: "Billable and not", short: "Any billing" },
  { value: "yes", label: "Billable only", short: "Billable" },
  { value: "no", label: "Non-billable only", short: "Non-billable" },
];

export const GROUP_BY_OPTIONS: { value: GroupBy; label: string }[] = [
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
