import type { BillableChoice } from "./generated/BillableChoice";
import type { ReportFilterInput } from "./generated/ReportFilterInput";
import type { GroupBy } from "./generated/GroupBy";
import type { PeriodInput } from "./generated/PeriodInput";
import type { PresetKind } from "./generated/PresetKind";

export type ReportTab = "summary" | "detailed" | "weekly";
export type PresetChoice = PresetKind | "custom";
export type ShiftDirection = -1 | 1;

export type ReportTabOption = { value: ReportTab; label: string };
export type BillableOption = { value: BillableChoice; label: string; short: string };
export type GroupByOption = { value: GroupBy; label: string };

export type KpiPartKind = "value" | "unit" | "currency";
export type KpiPart = { text: string; kind: KpiPartKind };

/** The query a screen shares with the export dialog. */
export type ReportScope = { period: PeriodInput; filter: ReportFilterInput; group_by: GroupBy };
