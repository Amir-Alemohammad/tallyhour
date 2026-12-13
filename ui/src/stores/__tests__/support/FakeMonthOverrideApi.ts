import { vi } from "vitest";
import type { MonthOverrideApi } from "../../../types/api";
import type { MonthOverrideView } from "../../../types/generated/MonthOverrideView";

export class FakeMonthOverrideApi implements MonthOverrideApi {
  private rows: MonthOverrideView[] = [];

  list = vi.fn<MonthOverrideApi["list"]>().mockImplementation(async () => this.rows);
  set = vi.fn<MonthOverrideApi["set"]>().mockImplementation(async (yearMonth, hours) => {
    const others = this.rows.filter((row) => row.year_month !== yearMonth);
    this.rows = [...others, { year_month: yearMonth, hours: Number(hours) }].sort((a, b) =>
      a.year_month.localeCompare(b.year_month),
    );
    return this.rows;
  });
  remove = vi.fn<MonthOverrideApi["remove"]>().mockImplementation(async (yearMonth) => {
    this.rows = this.rows.filter((row) => row.year_month !== yearMonth);
    return this.rows;
  });
}
