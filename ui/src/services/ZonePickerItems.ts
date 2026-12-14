import type { ZoneOption } from "../types/generated/ZoneOption";
import type { PickerItem } from "../types/picker";

/** Zone options as picker rows; the first option is System, whose value is `null`. */
export class ZonePickerItems {
  static from(options: ZoneOption[]): PickerItem<string | null>[] {
    return options.map((option, index) => ({
      value: index === 0 ? null : option.name,
      label: option.label,
    }));
  }
}
