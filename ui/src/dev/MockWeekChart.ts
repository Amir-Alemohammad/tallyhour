import { MOCK_EXPORT } from "../constants/mock";
import { MINUTES_PER_HOUR } from "../constants/time";
import type { PreviewChart } from "../types/generated/PreviewChart";
import type { WeeklyView } from "../types/generated/WeeklyView";

/** The weekly preview's chart over the mock weekly view: duplicate of `PreviewChartMapper`. */
export class MockWeekChart {
  static of(weekly: WeeklyView): PreviewChart {
    const minutes = weekly.totals.map((text) => MockWeekChart.minutes(text));
    const tallest = Math.max(0, ...minutes);
    return {
      bars: weekly.columns.map((label, index) => ({
        label,
        value: weekly.totals[index],
        percent: tallest > 0 ? Math.round((100 * minutes[index]) / tallest) : 0,
      })),
      total_label: MOCK_EXPORT.weekTotalLabel,
      total: weekly.total,
    };
  }

  /** `27:10` as 1630. */
  private static minutes(text: string): number {
    const [hours, minutes] = text.split(":").map(Number);
    return hours * MINUTES_PER_HOUR + minutes;
  }
}
