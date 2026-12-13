import type { PickerItem, PickerRow } from "../types/picker";

export class PickerFilter {
  static visible<V>(items: PickerItem<V>[], query: string): PickerRow<V>[] {
    const needle = query.trim().toLowerCase();
    return items
      .filter((item) => !needle || item.label.toLowerCase().includes(needle))
      .map((item, index) => ({
        ...item,
        showSeparator: Boolean(item.separator) && !needle && index > 0,
      }));
  }
}
