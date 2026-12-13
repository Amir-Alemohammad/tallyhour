import { COMMANDS } from "../constants/commands";
import type { MonthOverrideApi } from "../types/api";
import type { MonthOverrideView } from "../types/generated/MonthOverrideView";
import { TauriBridge } from "./TauriBridge";

export class MonthOverrideService implements MonthOverrideApi {
  list(): Promise<MonthOverrideView[]> {
    return TauriBridge.invoke(COMMANDS.listMonthOverrides);
  }
  set(yearMonth: string, hours: string): Promise<MonthOverrideView[]> {
    return TauriBridge.invoke(COMMANDS.setMonthOverride, { year_month: yearMonth, hours });
  }
  remove(yearMonth: string): Promise<MonthOverrideView[]> {
    return TauriBridge.invoke(COMMANDS.removeMonthOverride, { year_month: yearMonth });
  }
}
