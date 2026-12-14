import { describe, expect, it } from "vitest";
import { TimeText } from "../TimeText";

describe("TimeText", () => {
  it("normalizes typed times", () => {
    for (const [input, out] of [
      ["930", "09:30"],
      ["9:30", "09:30"],
      ["1745", "17:45"],
      ["9", "09:00"],
      ["9.30", "09:30"],
      [" 0930 ", "09:30"],
      ["2460", "2460"],
      ["abc", "abc"],
    ])
      expect(TimeText.normalize(input)).toBe(out);
  });

  it("validates strict HH:MM", () => {
    expect(TimeText.isValid("09:30")).toBe(true);
    expect(TimeText.isValid("24:00")).toBe(false);
    expect(TimeText.isValid("9:30")).toBe(false);
  });

  it("previews span minutes like the Rust rule", () => {
    expect(TimeText.spanMinutes("09:00", "10:30")).toBe(90);
    expect(TimeText.spanMinutes("23:30", "01:15")).toBe(105);
    expect(TimeText.spanMinutes("09:00", "09:00")).toBe(0);
    expect(TimeText.spanMinutes("9:3x", "10:00")).toBeNull();
  });
});
