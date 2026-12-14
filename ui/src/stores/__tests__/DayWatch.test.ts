import { writable } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Instants } from "../../test/Instants";
import { ClockScope } from "../../test/ClockScope";
import { DayWatch } from "../DayWatch";

describe("DayWatch", () => {
  let clock: ReturnType<typeof writable<number>>;
  let timer: { refresh: ReturnType<typeof vi.fn<() => Promise<void>>> };

  const scope = new ClockScope();
  afterEach(() => scope.leave());

  beforeEach(() => {
    clock = writable(Instants.december(12, 23, 58));
    timer = { refresh: vi.fn<() => Promise<void>>().mockResolvedValue(undefined) };
  });

  it("does nothing while the date stays the same", () => {
    const stop = new DayWatch({ now: clock }, timer).start();
    clock.set(Instants.december(12, 23, 59));
    expect(timer.refresh).not.toHaveBeenCalled();
    stop();
  });

  it("refreshes once when the local date changes", () => {
    const stop = new DayWatch({ now: clock }, timer).start();
    clock.set(Instants.december(13, 0, 0));
    clock.set(Instants.december(13, 0, 1));
    clock.set(Instants.december(13, 9, 0));
    expect(timer.refresh).toHaveBeenCalledTimes(1);
    clock.set(Instants.december(14, 0, 0));
    expect(timer.refresh).toHaveBeenCalledTimes(2);
    stop();
  });

  it("does not refresh for the first reading", () => {
    const stop = new DayWatch({ now: clock }, timer).start();
    expect(timer.refresh).not.toHaveBeenCalled();
    stop();
  });

  it("stops watching after the cleanup", () => {
    const stop = new DayWatch({ now: clock }, timer).start();
    stop();
    clock.set(Instants.december(13, 0, 0));
    expect(timer.refresh).not.toHaveBeenCalled();
  });

  it("rolls over at midnight in the chosen zone, not the browser's", () => {
    scope.enter("Asia/Tehran");
    clock.set(Date.parse("2026-11-30T20:00:00Z"));
    const stop = new DayWatch({ now: clock }, timer).start();
    clock.set(Date.parse("2026-11-30T20:29:00Z"));
    expect(timer.refresh).not.toHaveBeenCalled();
    clock.set(Date.parse("2026-11-30T20:31:00Z"));
    expect(timer.refresh).toHaveBeenCalledTimes(1);
    stop();
  });
});
