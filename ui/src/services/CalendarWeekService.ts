import { COMMANDS } from "../constants/commands";
import type { CalendarApi } from "../types/api";
import type { CalendarWeekView } from "../types/generated/CalendarWeekView";
import { TauriBridge } from "./TauriBridge";

export class CalendarWeekService implements CalendarApi {
  week(offset: number): Promise<CalendarWeekView> {
    return TauriBridge.invoke(COMMANDS.calendarWeek, { offset });
  }
}
