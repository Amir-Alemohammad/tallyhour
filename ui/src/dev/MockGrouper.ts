import { MOCK_REPORT_TEXT } from "../constants/mock";
import { DateText } from "../services/DateText";
import type { GroupBy } from "../types/generated/GroupBy";
import type { MockGroup, MockReportRow } from "../types/mock";

/**
 * Sums report rows into groups: sanctioned Rust-authoritative duplicate (ruling F12) of the core
 * `Grouper`. Day groups are chronological; the others go by minutes descending, then name.
 */
export class MockGrouper {
  static group(rows: MockReportRow[], by: GroupBy): MockGroup[] {
    const groups = new Map<string, MockGroup>();
    for (const row of rows) {
      for (const seed of MockGrouper.seeds(row, by)) {
        const group = groups.get(seed.key) ?? seed;
        group.minutes += row.minutes;
        group.entryCount += 1;
        groups.set(seed.key, group);
      }
    }
    return [...groups.values()].sort((a, b) => MockGrouper.order(a, b, by));
  }

  /** The keys of the groups a row counts toward (several for tag grouping). */
  static keys(row: MockReportRow, by: GroupBy): string[] {
    return MockGrouper.seeds(row, by).map((seed) => seed.key);
  }

  private static seeds(row: MockReportRow, by: GroupBy): MockGroup[] {
    switch (by) {
      case "project":
        return [
          MockGrouper.seed(
            row.project_id === null ? MOCK_REPORT_TEXT.noProjectKey : String(row.project_id),
            row.project_name,
            row.project_color,
            null,
          ),
        ];
      case "tag":
        return MockGrouper.tagSeeds(row);
      case "day":
        return [
          MockGrouper.seed(
            DateText.iso(row.date),
            DateText.dayLabel(row.date, row.date),
            null,
            null,
          ),
        ];
      case "description": {
        const name = row.description || MOCK_REPORT_TEXT.noDescription;
        return [MockGrouper.seed(name, name, row.project_color, row.project_name)];
      }
    }
  }

  private static tagSeeds(row: MockReportRow): MockGroup[] {
    const names = row.tag_names.length > 0 ? row.tag_names : [MOCK_REPORT_TEXT.noTag];
    return names.map((name) => MockGrouper.seed(name, name, null, null));
  }

  private static seed(
    key: string,
    name: string,
    color: string | null,
    subtitle: string | null,
  ): MockGroup {
    return { key, name, color, subtitle, minutes: 0, entryCount: 0 };
  }

  private static order(a: MockGroup, b: MockGroup, by: GroupBy): number {
    if (by === "day") return MockGrouper.compareText(a.key, b.key);
    return b.minutes - a.minutes || MockGrouper.compareText(a.name, b.name);
  }

  /** Byte-wise like Rust's `str` ordering, not locale-aware. */
  private static compareText(a: string, b: string): number {
    return a < b ? -1 : a > b ? 1 : 0;
  }
}
