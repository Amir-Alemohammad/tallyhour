import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ReportPeriodStore } from "../ReportPeriodStore";
import { ToastStore } from "../ToastStore";
import type { PeriodView } from "../../types/generated/PeriodView";
import { FakeReportsApi } from "./support/FakeReportsApi";

describe("ReportPeriodStore", () => {
  const week = { start: "2026-12-07", end: "2026-12-13" };
  let api: FakeReportsApi;
  let store: ReportPeriodStore;
  let toasts: ToastStore;

  beforeEach(() => {
    api = new FakeReportsApi();
    store = new ReportPeriodStore(api, new ToastStore());
  });

  it("starts on last month and keeps a chosen period across loads", async () => {
    await store.load();
    expect(get(store.period)).toEqual({ start: "2026-11-01", end: "2026-11-30" });
    expect(get(store.preset)).toBe("lastMonth");
    store.choose(week, "thisWeek");
    await store.load();
    expect(get(store.period)).toEqual(week);
    expect(api.presets).toHaveBeenCalledTimes(2);
  });

  it("shifting asks Rust and marks the period custom", async () => {
    await store.load();
    api.shiftPeriod.mockResolvedValueOnce({
      start: "2026-10-01",
      end: "2026-10-31",
      label: "Oct 1 – Oct 31, 2026",
    });
    expect(await store.shift(-1)).toBe(true);
    expect(get(store.period)).toEqual({ start: "2026-10-01", end: "2026-10-31" });
    expect(get(store.preset)).toBe("custom");
  });

  it("two quick shifts run in order, each from the period the last produced", async () => {
    await store.load();
    let releaseFirst!: (v: PeriodView) => void;
    api.shiftPeriod.mockImplementationOnce(() => new Promise((r) => (releaseFirst = r)));
    api.shiftPeriod.mockResolvedValueOnce({
      start: "2026-09-01",
      end: "2026-09-30",
      label: "Sep 1 – Sep 30, 2026",
    });
    const first = store.shift(-1);
    const second = store.shift(-1);
    await Promise.resolve();
    expect(api.shiftPeriod).toHaveBeenCalledTimes(1);
    releaseFirst({ start: "2026-10-01", end: "2026-10-31", label: "Oct 1 – Oct 31, 2026" });
    expect(await first).toBe(true);
    expect(await second).toBe(true);
    expect(api.shiftPeriod).toHaveBeenLastCalledWith(
      { start: "2026-10-01", end: "2026-10-31" },
      -1,
    );
    expect(get(store.period)).toEqual({ start: "2026-09-01", end: "2026-09-30" });
  });

  it("a failed shift toasts, returns false and keeps the period", async () => {
    toasts = new ToastStore();
    store = new ReportPeriodStore(api, toasts);
    await store.load();
    api.shiftPeriod.mockRejectedValueOnce({ code: "invalid_input", message: "Bad period" });
    expect(await store.shift(1)).toBe(false);
    expect(get(store.period)).toEqual({ start: "2026-11-01", end: "2026-11-30" });
    expect(get(store.preset)).toBe("lastMonth");
    expect(get(toasts.current)?.text).toBe("Bad period");
  });

  it("a shift that resolves after an explicit choice does not overwrite it", async () => {
    await store.load();
    let release!: (v: PeriodView) => void;
    api.shiftPeriod.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const shifting = store.shift(-1);
    await vi.waitFor(() => expect(api.shiftPeriod).toHaveBeenCalledTimes(1));
    store.choose(week, "thisWeek");
    release({ start: "2026-10-01", end: "2026-10-31", label: "Oct 1 – Oct 31, 2026" });
    expect(await shifting).toBe(false);
    expect(get(store.period)).toEqual(week);
    expect(get(store.preset)).toBe("thisWeek");
  });
});
