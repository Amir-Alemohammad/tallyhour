import { NO_PROJECT_LABEL } from "../constants/tracker";
import { MOCK_NO_PROJECT_COLOR } from "../constants/mock";
import { DateText } from "../services/DateText";
import type { ReportFilterInput } from "../types/generated/ReportFilterInput";
import type { MockEntry, MockPeriod, MockReportRow } from "../types/mock";
import type { MockDb } from "./MockDb";
import { MockSpan } from "./MockSpan";

/**
 * The rows every mock report is built from: sanctioned Rust-authoritative duplicate (ruling F12)
 * of the core `ReportRows`. Finished entries by the local date they start on, each rounded to
 * the setting, newest first.
 */
export class MockReportRows {
  constructor(private readonly db: MockDb) {}

  rows(period: MockPeriod, filter: ReportFilterInput): MockReportRow[] {
    return this.db
      .finished()
      .filter((entry) => MockReportRows.matches(entry, filter))
      .map((entry) => this.row(entry))
      .filter((row) => period.start <= row.date && row.date <= period.end)
      .sort((a, b) => b.entry.start_utc_ms - a.entry.start_utc_ms || b.entry.id - a.entry.id);
  }

  static total(rows: MockReportRow[]): number {
    return rows.reduce((sum, row) => sum + row.minutes, 0);
  }

  private row(entry: MockEntry): MockReportRow {
    const project = this.db.projects.find((p) => p.id === entry.project_id);
    return {
      entry,
      date: DateText.addDays(new Date(entry.start_utc_ms), 0),
      minutes: this.rounded(entry),
      description: entry.description,
      project_id: entry.project_id,
      project_name: project?.name ?? NO_PROJECT_LABEL,
      project_color: project?.color ?? MOCK_NO_PROJECT_COLOR,
      tag_names: entry.tag_ids.flatMap((id) => this.db.tags.find((t) => t.id === id)?.name ?? []),
      billable: entry.billable,
    };
  }

  /** The entry's minutes rounded half up to the rounding setting. */
  private rounded(entry: MockEntry): number {
    const minutes = MockSpan.minutes(entry.start_utc_ms, entry.end_utc_ms!);
    const rounding = this.db.settings.rounding;
    const step = rounding === "off" ? 0 : Number(rounding);
    return step === 0 ? minutes : Math.floor((minutes + step / 2) / step) * step;
  }

  private static matches(entry: MockEntry, filter: ReportFilterInput): boolean {
    const project = filter.project_id === null || entry.project_id === filter.project_id;
    const tag = filter.tag_id === null || entry.tag_ids.includes(filter.tag_id);
    const billable = filter.billable === "any" || entry.billable === (filter.billable === "yes");
    return project && tag && billable;
  }
}
