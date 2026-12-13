import { REPORTS_TEXT } from "../constants/reports";
import type { FilterOption } from "../types/generated/FilterOption";
import type { FilterOptions } from "../types/generated/FilterOptions";
import type { PickerItem } from "../types/picker";

/** Filter options as picker rows, each with its hours for the period. */
export class ReportPickerItems {
  static projects(options: FilterOptions): PickerItem<number | null>[] {
    const all = { value: null, label: REPORTS_TEXT.allProjects, meta: options.all_hours };
    return [all, ...ReportPickerItems.rows(options.projects)];
  }

  static tags(options: FilterOptions): PickerItem<number | null>[] {
    const all = { value: null, label: REPORTS_TEXT.allTags };
    return [all, ...ReportPickerItems.rows(options.tags)];
  }

  private static rows(options: FilterOption[]): PickerItem<number | null>[] {
    return options.map((option, index) => ({
      value: option.id,
      label: option.name,
      ...(option.color ? { color: option.color } : {}),
      meta: option.hours,
      ...(index === 0 ? { separator: true } : {}),
    }));
  }
}
