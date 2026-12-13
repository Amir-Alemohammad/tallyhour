import { describe, expect, it } from "vitest";
import { CalendarMonth } from "../CalendarMonth";

describe("CalendarMonth", () => {
  it("lays out months Monday-first", () => {
    const dec = CalendarMonth.cells(2026, 11); // Dec 1 2026 is a Tuesday
    expect(dec[0].day).toBeNull();
    expect(dec[1].iso).toBe("2026-12-01");
    expect(dec.filter((c) => c.day).length).toBe(31);
    expect(CalendarMonth.cells(2027, 1)[0].iso).toBe("2027-02-01"); // a Monday
    expect(CalendarMonth.title(2026, 11)).toBe("December 2026");
  });

  it("flags weekends", () => {
    const dec = CalendarMonth.cells(2026, 11);
    expect(dec.find((c) => c.iso === "2026-12-05")?.weekend).toBe(true);
    expect(dec.find((c) => c.iso === "2026-12-07")?.weekend).toBe(false);
  });

  it("encodes months as a steppable index", () => {
    const index = CalendarMonth.monthIndex(new Date(2026, 11, 13));
    expect(CalendarMonth.yearOf(index + 1)).toBe(2027);
    expect(CalendarMonth.monthOf(index + 1)).toBe(0);
    expect(CalendarMonth.monthOf(index - 1)).toBe(10);
  });
});
