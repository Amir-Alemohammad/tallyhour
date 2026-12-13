import { describe, expect, it } from "vitest";
import { WeekTotal } from "../WeekTotal";

const at = (iso: string) => new Date(iso).getTime();

describe("WeekTotal.live", () => {
  it("returns the stored minutes when idle", () => {
    expect(WeekTotal.live(100, null, at("2026-12-11T10:00:00"))).toBe(100);
  });

  it("adds whole running minutes, floored", () => {
    const now = at("2026-12-11T10:24:05");
    expect(WeekTotal.live(1820, now - 84 * 60_000 - 59_000, now)).toBe(1904);
  });

  it("counts only the part since Monday for a timer started last Sunday", () => {
    const now = at("2026-12-07T01:30:00");
    expect(WeekTotal.live(0, at("2026-12-06T22:00:00"), now)).toBe(90);
  });

  it("treats Sunday as the last day of the week", () => {
    const now = at("2026-12-13T12:00:00");
    expect(WeekTotal.live(0, at("2026-12-06T22:00:00"), now)).toBe(6 * 1440 + 12 * 60);
  });
});
