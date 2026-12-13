import {
  MOCK_CHART,
  MOCK_CHART_HEADROOM,
  MOCK_PROJECT_PALETTE,
  MOCK_REPORT_TEXT,
} from "../constants/mock";
import { DAYS_PER_WEEK } from "../constants/time";
import { DateText } from "../services/DateText";
import { DurationText } from "../services/DurationText";
import { MonthText } from "../services/MonthText";
import type { ChartBarView } from "../types/generated/ChartBarView";
import type { ChartView } from "../types/generated/ChartView";
import type { GroupBy } from "../types/generated/GroupBy";
import type { GroupView } from "../types/generated/GroupView";
import type { WeeklyView } from "../types/generated/WeeklyView";
import type { MockFraction, MockGroup, MockPeriod, MockReportRow } from "../types/mock";
import { MockCalendar } from "./MockCalendar";
import { MockFractions } from "./MockFractions";
import { MockGrouper } from "./MockGrouper";
import type { MockPay } from "./MockPay";
import type { MockRequired } from "./MockRequired";
import { MockText } from "./MockText";

type Bucket = { label: string; minutes: number; target: MockFraction; weekend: boolean };

/**
 * The chart, group table and weekly matrix of a report: sanctioned Rust-authoritative duplicate
 * (ruling F12) of `ChartBuilder`, `Grouper`, `WeeklyBuilder` and their mappers, only for the mock.
 */
export class MockReportSections {
  constructor(private readonly pay: MockPay) {}

  chart(rows: MockReportRow[], period: MockPeriod, required: MockRequired): ChartView {
    const daily = MockCalendar.days(period) <= MOCK_CHART.dailyMaxDays;
    const buckets = daily
      ? MockReportSections.dailyBuckets(rows, period, required)
      : MockReportSections.monthlyBuckets(rows, period, required);
    const target = MockReportSections.targetLine(period, required, daily);
    const max = MockReportSections.maxMinutes(buckets, target);
    return {
      title: daily ? MOCK_CHART.titleDaily : MOCK_CHART.titleMonthly,
      target: DurationText.hm(MockFractions.rounded(target)),
      target_percent: MockFractions.percent(target, max),
      bars: buckets.map((bucket) => MockReportSections.bar(bucket, max)),
      ticks: MockReportSections.ticks(buckets),
    };
  }

  /** One line per group; the value is the group's minutes at the period's minute rate. */
  groups(rows: MockReportRow[], by: GroupBy, rate: MockFraction): GroupView[] {
    const total = MockFractions.of(MockReportSections.sum(rows));
    return MockGrouper.group(rows, by).map((group, index) => ({
      key: group.key,
      name: group.name,
      color: MockReportSections.color(group, index),
      sub: MockReportSections.sub(group),
      hours: DurationText.hm(group.minutes),
      share: `${MockFractions.percent(MockFractions.of(group.minutes), total)}%`,
      value: this.pay.money(MockFractions.times(rate, MockFractions.of(group.minutes))),
    }));
  }

  weekly(rows: MockReportRow[], period: MockPeriod, by: GroupBy): WeeklyView {
    const columns = MockReportSections.weeks(period);
    const inWeek = (week: MockPeriod) =>
      rows.filter((row) => week.start <= row.date && row.date <= week.end);
    const totals = columns.map((week) => MockReportSections.sum(inWeek(week)));
    return {
      columns: columns.map((week) => MockReportSections.weekLabel(week)),
      rows: MockGrouper.group(rows, by).map((group, index) => ({
        key: group.key,
        name: group.name,
        color: MockReportSections.color(group, index),
        cells: columns.map((week) => {
          const minutes = MockReportSections.sum(
            inWeek(week).filter((row) => MockGrouper.keys(row, by).includes(group.key)),
          );
          return { text: DurationText.hm(minutes), empty: minutes === 0 };
        }),
        total: DurationText.hm(group.minutes),
      })),
      totals: totals.map((minutes) => DurationText.hm(minutes)),
      total: DurationText.hm(totals.reduce((sum, minutes) => sum + minutes, 0)),
    };
  }

  private static sum(rows: MockReportRow[]): number {
    return rows.reduce((sum, row) => sum + row.minutes, 0);
  }

  private static color(group: MockGroup, index: number): string {
    return group.color ?? MOCK_PROJECT_PALETTE[index % MOCK_PROJECT_PALETTE.length];
  }

  private static sub(group: MockGroup): string {
    const entries = MockText.entries(group.entryCount);
    return group.subtitle === null
      ? entries
      : `${group.subtitle}${MOCK_REPORT_TEXT.subtitleSeparator}${entries}`;
  }

  /** Mondays to Sundays clipped to the period: one column per week touched. */
  private static weeks(period: MockPeriod): MockPeriod[] {
    const weeks: MockPeriod[] = [];
    for (
      let monday = MockCalendar.mondayOf(period.start);
      monday <= period.end;
      monday = DateText.addDays(monday, DAYS_PER_WEEK)
    ) {
      const sunday = DateText.addDays(monday, DAYS_PER_WEEK - 1);
      weeks.push({
        start: monday > period.start ? monday : period.start,
        end: sunday < period.end ? sunday : period.end,
      });
    }
    return weeks;
  }

  /** `Nov 1`, `Nov 2–8`, `Nov 30–Dec 6`. */
  private static weekLabel({ start, end }: MockPeriod): string {
    if (start.getTime() === end.getTime()) return MockText.day(start);
    const sameMonth =
      start.getMonth() === end.getMonth() && start.getFullYear() === end.getFullYear();
    const endLabel = sameMonth ? String(end.getDate()) : MockText.day(end);
    return `${MockText.day(start)}${MOCK_REPORT_TEXT.rangeSeparator}${endLabel}`;
  }

  private static dailyBuckets(
    rows: MockReportRow[],
    period: MockPeriod,
    required: MockRequired,
  ): Bucket[] {
    return MockCalendar.eachDay(period).map((day) => ({
      label: MockText.day(day),
      minutes: MockReportSections.sum(rows.filter((row) => row.date.getTime() === day.getTime())),
      target: required.dayTarget(day),
      weekend: !MockCalendar.isWeekday(day),
    }));
  }

  private static monthlyBuckets(
    rows: MockReportRow[],
    period: MockPeriod,
    required: MockRequired,
  ): Bucket[] {
    return MockCalendar.months(period).map((month) => {
      const part = MockCalendar.within(period, month);
      const inMonth = rows.filter(
        (row) => row.date.getFullYear() === month.year && row.date.getMonth() === month.month0,
      );
      return {
        label: MonthText.label(MonthText.format(month)),
        minutes: MockReportSections.sum(inMonth),
        target: part === null ? MockFractions.of(0) : required.minutes(part),
        weekend: false,
      };
    });
  }

  private static targetLine(
    period: MockPeriod,
    required: MockRequired,
    daily: boolean,
  ): MockFraction {
    const divisor = daily ? MockCalendar.weekdays(period) : MockCalendar.months(period).length;
    if (divisor === 0) return MockFractions.of(0);
    return MockFractions.over(required.minutes(period), MockFractions.of(divisor));
  }

  private static maxMinutes(buckets: Bucket[], target: MockFraction): MockFraction {
    const largest = Math.max(0, ...buckets.map((bucket) => bucket.minutes));
    const headroom = MockFractions.times(target, MOCK_CHART_HEADROOM);
    const floor = MockFractions.of(Math.max(MOCK_CHART.minMaxMinutes, largest));
    return MockFractions.max(headroom, floor);
  }

  private static bar(bucket: Bucket, max: MockFraction): ChartBarView {
    const minutes = MockFractions.of(bucket.minutes);
    const met = MockFractions.compare(minutes, bucket.target) >= 0;
    return {
      label: bucket.label,
      tip: `${bucket.label}: ${DurationText.hm(bucket.minutes)}`,
      height_percent: MockFractions.percent(minutes, max),
      tone: met || bucket.weekend ? "ok" : "warn",
    };
  }

  /** Labels at every `step`-th bucket, at most `maxTicks`. */
  private static ticks(buckets: Bucket[]): string[] {
    const step = Math.max(1, Math.floor((buckets.length - 1) / MOCK_CHART.tickGaps));
    return buckets
      .filter((_, index) => index % step === 0)
      .slice(0, MOCK_CHART.maxTicks)
      .map((bucket) => bucket.label);
  }
}
