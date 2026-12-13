import { DateText } from "../services/DateText";
import { MockPeriods } from "./MockPeriods";

/** Local-day helpers shared by the import and restore mocks. */
export class MockDays {
  /** Local midnight of the day holding `ms`. */
  static startOfDay(ms: number): Date {
    return DateText.addDays(new Date(ms), 0);
  }

  /** `Nov 3 – Nov 13, 2026`: the local days from the earliest to the latest of `ms`. */
  static rangeLabel(ms: readonly number[]): string {
    const days = ms.map((value) => MockDays.startOfDay(value).getTime());
    const first = days.reduce((a, b) => Math.min(a, b));
    const last = days.reduce((a, b) => Math.max(a, b));
    return MockPeriods.label(new Date(first), new Date(last));
  }
}
