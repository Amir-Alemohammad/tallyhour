import { describe, expect, it } from "vitest";
import { WeekTotal } from "../WeekTotal";

const at = (iso: string) => new Date(iso).getTime();

describe("WeekTotal.live", () => {
  it("returns the stored minutes when idle", () => {
    expect(WeekTotal.live(100, null, at("2026-12-11T10:00:00"))).toBe(100);
  });

  it("adds the running minutes rounded half up", () => {
    const now = at("2026-12-11T10:24:05");
    expect(WeekTotal.live(1820, now - 84 * 60_000 - 29_000, now)).toBe(1904);
    expect(WeekTotal.live(1820, now - 84 * 60_000 - 30_000, now)).toBe(1905);
  });

  it("adds nothing for a timer started before this week's Monday (it belongs to last week)", () => {
    const now = at("2026-12-07T01:30:00");
    expect(WeekTotal.live(10, at("2026-12-06T22:00:00"), now)).toBe(10);
  });

  it("counts a timer started at Monday 00:00 in full, through Sunday", () => {
    const now = at("2026-12-13T12:00:00");
    expect(WeekTotal.live(0, at("2026-12-07T00:00:00"), now)).toBe(6 * 1440 + 12 * 60);
  });
});
