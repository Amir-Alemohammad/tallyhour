import { describe, expect, it } from "vitest";
import { ZoneClock } from "../ZoneClock";

const INSTANT = Date.parse("2026-11-30T22:45:00Z");

describe("ZoneClock", () => {
  it("reads the date, clock and weekday in Tehran", () => {
    const zone = new ZoneClock("Asia/Tehran");
    expect(zone.isoDate(INSTANT)).toBe("2026-12-01");
    expect(zone.clock(INSTANT)).toBe("02:15");
    expect(zone.weekday(INSTANT)).toBe(2);
  });

  it("reads the date and clock in Los Angeles", () => {
    const zone = new ZoneClock("America/Los_Angeles");
    expect(zone.isoDate(INSTANT)).toBe("2026-11-30");
    expect(zone.clock(INSTANT)).toBe("14:45");
  });

  it("returns today as a local-midnight Date carrying the zone's calendar date", () => {
    const today = new ZoneClock("Asia/Tehran").today(INSTANT);
    expect([today.getFullYear(), today.getMonth(), today.getDate()]).toEqual([2026, 11, 1]);
    expect([today.getHours(), today.getMinutes()]).toEqual([0, 0]);
  });
});
