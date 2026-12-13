import { vi } from "vitest";
import { CalendarFixture } from "../../../test/CalendarFixture";
import type { CalendarApi } from "../../../types/api";

export class FakeCalendarApi implements CalendarApi {
  week = vi.fn<CalendarApi["week"]>().mockResolvedValue(CalendarFixture.week());
}
