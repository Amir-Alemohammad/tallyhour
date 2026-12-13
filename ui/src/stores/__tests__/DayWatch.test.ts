import { writable } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { DayWatch } from "../DayWatch";

describe("DayWatch", () => {
  let clock: ReturnType<typeof writable<number>>;
  let timer: { refresh: ReturnType<typeof vi.fn<() => Promise<void>>> };

  const at = (day: number, hour: number, minute = 0) =>
    new Date(2026, 11, day, hour, minute, 0).getTime();

  beforeEach(() => {
    clock = writable(at(12, 23, 58));
    timer = { refresh: vi.fn<() => Promise<void>>().mockResolvedValue(undefined) };
  });

  it("does nothing while the date stays the same", () => {
    const stop = new DayWatch({ now: clock }, timer).start();
    clock.set(at(12, 23, 59));
    expect(timer.refresh).not.toHaveBeenCalled();
    stop();
  });

  it("refreshes once when the local date changes", () => {
    const stop = new DayWatch({ now: clock }, timer).start();
    clock.set(at(13, 0, 0));
    clock.set(at(13, 0, 1));
    clock.set(at(13, 9, 0));
    expect(timer.refresh).toHaveBeenCalledTimes(1);
    clock.set(at(14, 0, 0));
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
    clock.set(at(13, 0, 0));
    expect(timer.refresh).not.toHaveBeenCalled();
  });
});
