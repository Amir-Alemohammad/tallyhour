// Pinned before any Date is built: New York changes its clocks on 2026-03-08,
// so a day count taken from local timestamps would not be a whole number.
process.env.TZ = "America/New_York";

import { describe, expect, it } from "vitest";
import type { PresetView } from "../../types/generated/PresetView";
import { RangeDraft } from "../RangeDraft";

const nov = { start: "2026-11-01", end: "2026-11-30" };
const thisYear: PresetView = {
  kind: "thisYear",
  label: "This year",
  period: { start: "2026-01-01", end: "2026-12-31", label: "2026" },
};

describe("RangeDraft", () => {
  it("runs in the pinned DST zone", () => {
    expect(new Date(2026, 2, 8, 12).getTimezoneOffset()).toBe(240);
    expect(new Date(2026, 2, 1, 12).getTimezoneOffset()).toBe(300);
  });

  it("follows the mockup's two-click range", () => {
    const draft = RangeDraft.open(nov, "lastMonth");
    expect([draft.fromLabel, draft.toLabel, draft.hint]).toEqual([
      "Nov 1, 2026",
      "Nov 30, 2026",
      "30 days selected",
    ]);
    const first = draft.pickDay("2026-11-20");
    expect([first.preset, first.toLabel, first.hint, first.mark("2026-11-20")]).toEqual([
      "custom",
      "—",
      "Now click the end date",
      "selected",
    ]);
    expect(first.result().period).toEqual({ start: "2026-11-20", end: "2026-11-20" });
    const second = first.pickDay("2026-11-10");
    expect([
      second.mark("2026-11-15"),
      second.mark("2026-11-10"),
      second.mark("2026-11-21"),
      second.hint,
    ]).toEqual(["inside", "selected", "none", "11 days selected"]);
    expect(second.result()).toEqual({
      period: { start: "2026-11-10", end: "2026-11-20" },
      preset: "custom",
    });
  });

  it("says 1 day when both clicks land on the same day", () => {
    const draft = RangeDraft.open(nov, "lastMonth").pickDay("2026-11-05").pickDay("2026-11-05");
    expect(draft.hint).toBe("1 day selected");
  });

  it("a preset fills the range and moves the view to its start", () => {
    const draft = RangeDraft.open(nov, "lastMonth").choosePreset(thisYear);
    expect(draft.result()).toEqual({
      period: { start: "2026-01-01", end: "2026-12-31" },
      preset: "thisYear",
    });
    expect(draft.view).toBe(2026 * 12);
  });

  it("Custom range keeps the dates, and step moves the view", () => {
    const draft = RangeDraft.open(nov, "lastMonth").chooseCustom();
    expect(draft.result()).toEqual({ period: nov, preset: "custom" });
    expect(draft.step(2).view).toBe(2026 * 12 + 10 + 2);
    expect(draft.view).toBe(2026 * 12 + 10);
  });

  it("counts days across a DST change", () => {
    const march = RangeDraft.open({ start: "2026-03-01", end: "2026-03-31" }, "custom");
    expect(march.hint).toBe("31 days selected");
    const spring = RangeDraft.open({ start: "2026-03-08", end: "2026-03-09" }, "custom");
    expect(spring.hint).toBe("2 days selected");
    const autumn = RangeDraft.open({ start: "2026-10-31", end: "2026-11-02" }, "custom");
    expect(autumn.hint).toBe("3 days selected");
  });
});
