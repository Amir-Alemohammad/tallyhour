import {
  MOCK_ANY_FILTER,
  MOCK_FULL_PERCENT,
  MOCK_OVERTIME,
  MOCK_REPORT_TEXT,
} from "../constants/mock";
import { DurationText } from "../services/DurationText";
import { MonthText } from "../services/MonthText";
import type { YearMonthParts } from "../types/calendar";
import type { DetailPage } from "../types/generated/DetailPage";
import type { FilterOption } from "../types/generated/FilterOption";
import type { FilterOptions } from "../types/generated/FilterOptions";
import type { ReportFilterInput } from "../types/generated/ReportFilterInput";
import type { ReportKpis } from "../types/generated/ReportKpis";
import type { ReportQuery } from "../types/generated/ReportQuery";
import type { ReportView } from "../types/generated/ReportView";
import type { RequiredNote } from "../types/generated/RequiredNote";
import type { MockPeriod, MockReportRow, MockSettlement } from "../types/mock";
import { MockCalendar } from "./MockCalendar";
import type { MockDb } from "./MockDb";
import { MockFractions } from "./MockFractions";
import type { MockMoney } from "./MockMoney";
import type { MockPay } from "./MockPay";
import { MockPeriods } from "./MockPeriods";
import type { MockRequired } from "./MockRequired";
import { MockReportRows } from "./MockReportRows";
import type { MockReportSections } from "./MockReportSections";
import { MockSort } from "./MockSort";
import { MockText } from "./MockText";
import type { MockViews } from "./MockViews";

/**
 * Assembles the Reports screen for a query: sanctioned Rust-authoritative duplicate (ruling F12)
 * of `ReportService`, `ReportViewMapper`, `KpiMapper`, `RequiredNoteMapper`, `DetailMapper` and
 * `FilterOptionsBuilder`, only for checking the UI in a browser.
 */
export class MockReport {
  constructor(
    private readonly db: MockDb,
    private readonly views: MockViews,
    private readonly pay: MockPay,
    private readonly required: MockRequired,
    private readonly rows: MockReportRows,
    private readonly sections: MockReportSections,
    private readonly money: MockMoney,
  ) {}

  view(query: ReportQuery): ReportView {
    const period = MockPeriods.parse(query.period);
    const rows = this.rows.rows(period, query.filter);
    const worked = MockReportRows.total(rows);
    const pay = this.pay.settle(period, worked);
    const unfiltered = this.rows.rows(period, MOCK_ANY_FILTER);
    return {
      period: MockPeriods.view(period),
      entry_count: rows.length,
      empty: rows.length === 0,
      kpis: this.kpis(rows.length, worked, pay, this.requiredNote(period)),
      hourly_rate: this.money.text(pay.hourlyRate),
      chart: this.sections.chart(rows, period, this.required),
      groups: this.sections.groups(rows, query.group_by, pay.minuteRate),
      total_hours: DurationText.hm(worked),
      total_value: this.money.text(this.pay.value(pay, worked)),
      detail: this.detail(rows, Math.max(1, query.detail_limit)),
      weekly: this.sections.weekly(rows, period, query.group_by),
      options: this.options(unfiltered, query.filter),
    };
  }

  private kpis(count: number, worked: number, pay: MockSettlement, note: RequiredNote): ReportKpis {
    const percent = this.percentOfRequired(worked, pay);
    const gap = MockFractions.rounded(pay.difference);
    const extra = gap >= 0;
    return {
      worked: MockText.duration(worked, ""),
      worked_note:
        percent === null
          ? MockText.entries(count)
          : `${MockText.entries(count)} · ${percent}% of required`,
      progress_percent: Math.min(percent ?? 0, MOCK_FULL_PERCENT),
      met: extra,
      required: MockText.duration(MockFractions.rounded(pay.required), ""),
      required_note: note,
      difference_label: extra ? MOCK_REPORT_TEXT.labelExtra : MOCK_REPORT_TEXT.labelMissing,
      difference: MockText.duration(
        gap,
        extra ? MOCK_REPORT_TEXT.signExtra : MOCK_REPORT_TEXT.signMissing,
      ),
      difference_tone: extra ? "warn" : "danger",
      difference_note: this.differenceNote(extra),
      salary: this.money.parts(pay.total),
      salary_note: this.salaryNote(),
    };
  }

  /** Worked time as a whole percent of required; `null` when nothing is required. */
  private percentOfRequired(worked: number, pay: MockSettlement): number | null {
    if (MockFractions.isZero(pay.required)) return null;
    const share = MockFractions.over(MockFractions.of(worked * MOCK_FULL_PERCENT), pay.required);
    return MockFractions.rounded(share);
  }

  private differenceNote(extra: boolean): string {
    const settings = this.db.settings;
    if (extra) {
      return settings.overtime === "0"
        ? MOCK_REPORT_TEXT.notPaid
        : `${MOCK_REPORT_TEXT.paidAt}${MOCK_OVERTIME[settings.overtime].label}`;
    }
    const deducted = settings.pay_mode === "monthly" && settings.deduct_missing;
    return deducted ? MOCK_REPORT_TEXT.deducted : MOCK_REPORT_TEXT.notDeducted;
  }

  private salaryNote(): string {
    const settings = this.db.settings;
    if (settings.pay_mode === "hourly") return MOCK_REPORT_TEXT.salaryHourly;
    return settings.overtime === "0"
      ? MOCK_REPORT_TEXT.salaryOvertimeUnpaid
      : `${MOCK_REPORT_TEXT.salaryOvertimeAt}${MOCK_OVERTIME[settings.overtime].label}`;
  }

  private requiredNote(period: MockPeriod): RequiredNote {
    const months = MockCalendar.months(period);
    const whole = MockCalendar.monthPeriod(months[0]);
    const single =
      months.length === 1 &&
      period.start.getTime() === whole.start.getTime() &&
      period.end.getTime() === whole.end.getTime();
    return single ? this.monthNote(months[0]) : this.spreadNote(months);
  }

  private monthNote(month: YearMonthParts): RequiredNote {
    const hours = this.required.hours(month);
    const overridden = this.required.hasOverride(month);
    const kind = overridden
      ? MOCK_REPORT_TEXT.requiredOverridden
      : MOCK_REPORT_TEXT.requiredDefault;
    return {
      text: `${hours}h · ${kind}`,
      month: MonthText.format(month),
      month_label: MonthText.label(MonthText.format(month)),
      hours,
      overridden,
    };
  }

  private spreadNote(months: YearMonthParts[]): RequiredNote {
    const hours = months.map((month) => this.required.hours(month));
    const shared = hours.every((h) => h === hours[0]) ? hours[0] : null;
    return {
      text:
        shared === null
          ? MOCK_REPORT_TEXT.requiredDiffer
          : `${shared} h ${MOCK_REPORT_TEXT.requiredSpread}`,
      month: null,
      month_label: null,
      hours: shared ?? this.required.defaultHours(),
      overridden: false,
    };
  }

  private detail(rows: MockReportRow[], limit: number): DetailPage {
    return {
      rows: rows.slice(0, limit).map((row) => {
        const entry = this.views.entry(row.entry);
        const muted = entry.description === "";
        return {
          entry,
          date: MockText.day(row.date),
          description: muted ? MOCK_REPORT_TEXT.noDescription : entry.description,
          description_muted: muted,
          tags: entry.tag_names.join(MOCK_REPORT_TEXT.tagSeparator),
          duration: DurationText.hm(row.minutes),
        };
      }),
      total_count: rows.length,
      count_label: MockText.entries(rows.length),
      has_more: rows.length > limit,
    };
  }

  /** The pickers list the period's hours whatever is filtered; the active choice always stays. */
  private options(unfiltered: MockReportRow[], active: ReportFilterInput): FilterOptions {
    const hours = (rows: MockReportRow[]) => {
      const minutes = MockReportRows.total(rows);
      return minutes === 0 ? "" : DurationText.hm(minutes);
    };
    const projects: FilterOption[] = MockSort.byName(this.db.projects).flatMap((project) => {
      const own = unfiltered.filter((row) => row.project_id === project.id);
      const keep = !project.archived || own.length > 0 || active.project_id === project.id;
      return keep
        ? [{ id: project.id, name: project.name, color: project.color, hours: hours(own) }]
        : [];
    });
    const tags: FilterOption[] = MockSort.byName(this.db.tags).map((tag) => ({
      id: tag.id,
      name: tag.name,
      color: null,
      hours: hours(unfiltered.filter((row) => row.tag_names.includes(tag.name))),
    }));
    return { all_hours: DurationText.hm(MockReportRows.total(unfiltered)), projects, tags };
  }
}
