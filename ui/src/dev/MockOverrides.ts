import {
  MOCK_MAX_REQUIRED_HOURS,
  MOCK_OVERRIDE_HOURS,
  MOCK_OVERRIDE_MONTH,
  MOCK_OVERRIDE_PICK_MONTH,
} from "../constants/mock";
import type { MonthOverrideView } from "../types/generated/MonthOverrideView";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";

/** The month override commands; every one answers with the new list, newest month first. */
export class MockOverrides {
  constructor(private readonly db: MockDb) {}

  list(): MonthOverrideView[] {
    return [...this.db.overrides.entries()]
      .sort(([a], [b]) => b.localeCompare(a))
      .map(([year_month, hours]) => ({ year_month, hours }));
  }

  set(yearMonth: string, hoursText: string): MonthOverrideView[] {
    const month = MockOverrides.month(yearMonth);
    const typed = hoursText.trim();
    const hours = /^\d+$/.test(typed) ? Number(typed) : NaN;
    if (!(hours <= MOCK_MAX_REQUIRED_HOURS)) throw MockError.invalid(MOCK_OVERRIDE_HOURS);
    this.db.overrides.set(month, hours);
    return this.list();
  }

  remove(yearMonth: string): MonthOverrideView[] {
    this.db.overrides.delete(MockOverrides.month(yearMonth));
    return this.list();
  }

  private static month(text: string): string {
    if (!MOCK_OVERRIDE_MONTH.test(text)) throw MockError.invalid(MOCK_OVERRIDE_PICK_MONTH);
    return text;
  }
}
