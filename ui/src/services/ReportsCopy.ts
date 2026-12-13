import { GROUP_BY_OPTIONS, REPORTS_COPY } from "../constants/reports";
import type { GroupBy } from "../types/generated/GroupBy";

/** The Reports texts that carry a value. */
export class ReportsCopy {
  static groupTitle(by: GroupBy): string {
    return REPORTS_COPY.groupTitle(ReportsCopy.groupLabel(by));
  }

  static groupColumn(by: GroupBy): string {
    return ReportsCopy.groupLabel(by);
  }

  /** The lowercase noun of the grouping, as in "Hours by project". */
  static groupNoun(by: GroupBy): string {
    return ReportsCopy.groupLabel(by).toLowerCase();
  }

  static valueNote(rate: string): string {
    return REPORTS_COPY.valueNote(rate);
  }

  static targetNote(target: string): string {
    return REPORTS_COPY.targetNote(target);
  }

  static editRequired(monthLabel: string): string {
    return REPORTS_COPY.editRequired(monthLabel);
  }

  static requiredField(monthLabel: string): string {
    return REPORTS_COPY.requiredField(monthLabel);
  }

  private static groupLabel(by: GroupBy): string {
    return GROUP_BY_OPTIONS.find((option) => option.value === by)?.label ?? by;
  }
}
