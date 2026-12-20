import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { Instants } from "../../test/Instants";
import { ClockScope } from "../../test/ClockScope";
import { WeekTotal } from "../WeekTotal";

describe("WeekTotal.live", () => {
  const scope = new ClockScope();
  beforeEach(() => scope.enter("Europe/Madrid"));
  afterEach(() => scope.leave());

  it("returns the stored seconds when idle", () => {
    expect(WeekTotal.live(6000, null, Instants.at("2026-12-11T09:00:00Z"))).toBe(6000);
  });

  it("adds the running whole seconds, floored", () => {
    const now = Instants.at("2026-12-11T09:24:05Z");
    expect(WeekTotal.live(1820, now - 84_000 - 999, now)).toBe(1904);
    expect(WeekTotal.live(1820, now - 85_000, now)).toBe(1905);
  });

  it("adds nothing for a timer started before this week's Monday (it belongs to last week)", () => {
    const now = Instants.at("2026-12-07T00:30:00Z");
    expect(WeekTotal.live(600, Instants.at("2026-12-06T21:00:00Z"), now)).toBe(600);
  });

  it("counts a timer started at Monday 00:00 in full, through Sunday", () => {
    const now = Instants.at("2026-12-13T11:00:00Z");
    expect(WeekTotal.live(0, Instants.at("2026-12-06T23:00:00Z"), now)).toBe(
      (6 * 1440 + 12 * 60) * 60,
    );
  });

  it("counts a Sunday 23:00 Madrid start as this week once the zone is Tehran", () => {
    const start = Instants.at("2026-12-06T22:00:00Z");
    const now = Instants.at("2026-12-07T02:00:00Z");
    expect(WeekTotal.live(0, start, now)).toBe(0);
    scope.enter("Asia/Tehran");
    expect(WeekTotal.live(0, start, now)).toBe(240 * 60);
  });
});
