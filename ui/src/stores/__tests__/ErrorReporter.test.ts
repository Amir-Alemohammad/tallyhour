import { get } from "svelte/store";
import { describe, expect, it } from "vitest";
import { ErrorReporter } from "../ErrorReporter";
import { ToastStore } from "../ToastStore";

describe("ErrorReporter", () => {
  it("returns the result of a successful action", async () => {
    const reporter = new ErrorReporter(new ToastStore());
    expect(await reporter.run(async () => 5)).toBe(5);
  });

  it("toasts the payload message and returns null on failure", async () => {
    const toasts = new ToastStore();
    const result = await new ErrorReporter(toasts).run(() =>
      Promise.reject({ code: "database", message: "locked" }),
    );
    expect(result).toBeNull();
    expect(get(toasts.current)?.text).toBe("locked");
  });

  it("wraps a plain Error into a toast", async () => {
    const toasts = new ToastStore();
    await new ErrorReporter(toasts).run(() => Promise.reject(new Error("boom")));
    expect(get(toasts.current)?.text).toBe("boom");
  });
});
