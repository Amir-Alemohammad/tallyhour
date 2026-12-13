import type { BillableChoice } from "./generated/BillableChoice";
import type { GroupBy } from "./generated/GroupBy";
import type { PresetKind } from "./generated/PresetKind";

export type ReportTab = "summary" | "detailed" | "weekly";
export type PresetChoice = PresetKind | "custom";
export type ShiftDirection = -1 | 1;

export type ReportTabOption = { value: ReportTab; label: string };
export type BillableOption = { value: BillableChoice; label: string; short: string };
export type GroupByOption = { value: GroupBy; label: string };

export type KpiPartKind = "value" | "unit" | "currency";
export type KpiPart = { text: string; kind: KpiPartKind };
