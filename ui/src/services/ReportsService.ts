import { COMMANDS } from "../constants/commands";
import type { ReportsApi } from "../types/api";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { PeriodView } from "../types/generated/PeriodView";
import type { PresetView } from "../types/generated/PresetView";
import type { ReportQuery } from "../types/generated/ReportQuery";
import type { ReportView } from "../types/generated/ReportView";
import { TauriBridge } from "./TauriBridge";

export class ReportsService implements ReportsApi {
  getReport(query: ReportQuery): Promise<ReportView> {
    return TauriBridge.invoke(COMMANDS.getReport, { query });
  }
  presets(): Promise<PresetView[]> {
    return TauriBridge.invoke(COMMANDS.reportPresets);
  }
  shiftPeriod(period: PeriodInput, direction: number): Promise<PeriodView> {
    return TauriBridge.invoke(COMMANDS.shiftPeriod, { period, direction });
  }
}
