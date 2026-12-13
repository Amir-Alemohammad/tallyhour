import { describe, expect, it } from "vitest";
import { DateText } from "../DateText";

describe("DateText", () => {
  it("labels days with the year only when it differs", () => {
    const today = new Date(2026, 11, 13);
    expect(DateText.dayLabel(new Date(2026, 11, 11), today)).toBe("Fri, Dec 11");
    expect(DateText.dayLabel(new Date(2025, 11, 11), today)).toBe("Thu, Dec 11, 2025");
  });

  it("round-trips ISO dates at local midnight", () => {
    expect(DateText.iso(new Date(2026, 0, 5))).toBe("2026-01-05");
    const parsed = DateText.parse("2026-12-11");
    expect(parsed?.getHours()).toBe(0);
    expect(DateText.iso(parsed!)).toBe("2026-12-11");
    expect(DateText.parse("")).toBeNull();
    expect(DateText.parse("2026-13-40")).toBeNull();
  });

  it("adds days across month ends", () => {
    expect(DateText.iso(DateText.addDays(new Date(2026, 11, 31), 1))).toBe("2027-01-01");
    expect(DateText.iso(DateText.addDays(new Date(2026, 11, 13), -1))).toBe("2026-12-12");
  });

  it("writes a full date", () => {
    expect(DateText.full(new Date(2026, 10, 1))).toBe("Nov 1, 2026");
  });
});
