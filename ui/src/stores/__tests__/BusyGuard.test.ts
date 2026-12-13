import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import { BusyGuard } from "../BusyGuard";

describe("BusyGuard", () => {
  it("reports the action's value and is idle again afterwards", async () => {
    const guard = new BusyGuard();
    expect(await guard.run(async () => 7)).toEqual({ skipped: false, value: 7 });
    expect(get(guard.busy)).toBe(false);
  });

  it("reports a failed action (null value) as run, not skipped", async () => {
    const guard = new BusyGuard();
    expect(await guard.run(async () => null)).toEqual({ skipped: false, value: null });
  });

  it("reports a second run while one is in flight as skipped, without calling it", async () => {
    const guard = new BusyGuard();
    let release!: (v: number) => void;
    const first = guard.run(() => new Promise<number>((r) => (release = r)));
    let called = false;
    const second = await guard.run(async () => {
      called = true;
      return 1;
    });
    expect(second).toEqual({ skipped: true });
    expect(called).toBe(false);
    release(3);
    expect(await first).toEqual({ skipped: false, value: 3 });
  });

  it("is idle again after an action throws", async () => {
    const guard = new BusyGuard();
    await expect(
      guard.run(async () => {
        throw new Error("x");
      }),
    ).rejects.toThrow("x");
    expect(get(guard.busy)).toBe(false);
  });
});
