import { describe, expect, it } from "vitest";
import type { PickerItem } from "../../types/picker";
import { PickerFilter } from "../PickerFilter";

const ITEMS: PickerItem<string>[] = [
  { value: "", label: "No project", muted: true },
  { value: "1", label: "Platform API", color: "#4C8DFF", separator: true, meta: "40:00" },
  { value: "2", label: "Dashboard UI", color: "#F28C38" },
];

describe("PickerFilter", () => {
  it("filters by label and hides separators while searching", () => {
    expect(PickerFilter.visible(ITEMS, "").map((r) => r.showSeparator)).toEqual([
      false,
      true,
      false,
    ]);
    const rows = PickerFilter.visible(ITEMS, " PLAT ");
    expect(rows.map((r) => r.label)).toEqual(["Platform API"]);
    expect(rows[0].showSeparator).toBe(false);
  });
});
