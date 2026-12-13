import { describe, expect, it, vi } from "vitest";
import { DataSync } from "../DataSync";

describe("DataSync", () => {
  it("loads every part, and resolves only after all of them finished", async () => {
    const order: string[] = [];
    const part = (name: string) => ({
      load: vi.fn(async () => {
        await Promise.resolve();
        order.push(name);
      }),
    });
    const parts = [part("catalog"), part("settings"), part("theme")];
    await new DataSync(parts).refresh();
    expect(order).toEqual(["catalog", "settings", "theme"]);
    for (const p of parts) expect(p.load).toHaveBeenCalledTimes(1);
  });

  it("never rejects: a failing part does not stop the others", async () => {
    const error = vi.spyOn(console, "error").mockImplementation(() => {});
    const good = { load: vi.fn(async () => {}) };
    const bad = { load: vi.fn(async () => Promise.reject(new Error("boom"))) };
    await expect(new DataSync([bad, good]).refresh()).resolves.toBeUndefined();
    expect(good.load).toHaveBeenCalledTimes(1);
    expect(error).toHaveBeenCalledTimes(1);
    error.mockRestore();
  });
});
