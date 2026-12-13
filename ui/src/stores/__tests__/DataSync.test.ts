import { describe, expect, it, vi } from "vitest";
import { get } from "svelte/store";
import { DataSync } from "../DataSync";
import { ErrorReporter } from "../ErrorReporter";
import { ToastStore } from "../ToastStore";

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
    await new DataSync(parts, new ErrorReporter(new ToastStore())).refresh();
    expect(order).toEqual(["catalog", "settings", "theme"]);
    for (const p of parts) expect(p.load).toHaveBeenCalledTimes(1);
  });

  it("never rejects: a failing part is toasted and does not stop the others", async () => {
    const toasts = new ToastStore();
    const good = { load: vi.fn(async () => {}) };
    const bad = {
      load: vi.fn(async () => Promise.reject({ code: "invalid_input", message: "boom" })),
    };
    await expect(
      new DataSync([bad, good], new ErrorReporter(toasts)).refresh(),
    ).resolves.toBeUndefined();
    expect(good.load).toHaveBeenCalledTimes(1);
    expect(get(toasts.current)?.text).toBe("boom");
  });
});
