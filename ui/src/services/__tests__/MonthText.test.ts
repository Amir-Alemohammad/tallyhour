import { describe, expect, it } from "vitest";
import { MonthText } from "../MonthText";

describe("MonthText", () => {
  it("parses strict YYYY-MM only", () => {
    expect(MonthText.parse("2026-11")).toEqual({ year: 2026, month0: 10 });
    for (const bad of ["2026-13", "2026-00", "2026-1", "26-11", "2026-11-01", ""]) {
      expect(MonthText.parse(bad)).toBeNull();
    }
  });

  it("formats and labels", () => {
    expect(MonthText.format({ year: 2027, month0: 0 })).toBe("2027-01");
    expect(MonthText.label("2026-11")).toBe("Nov 2026");
    expect(MonthText.label("nope")).toBe("nope");
    expect(MonthText.of(new Date(2026, 11, 13))).toBe("2026-12");
  });
});
