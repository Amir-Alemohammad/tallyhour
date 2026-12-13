import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ErrorReporter } from "../ErrorReporter";
import { ToastStore } from "../ToastStore";

const GENERIC = "Something went wrong. Try again.";

describe("ErrorReporter", () => {
  let toasts: ToastStore;
  beforeEach(() => {
    toasts = new ToastStore();
    vi.spyOn(console, "error").mockImplementation(() => {});
  });

  it("returns the result of a successful action", async () => {
    expect(await new ErrorReporter(toasts).run(async () => 5)).toBe(5);
  });

  it("hides database, io and internal text behind a generic toast", async () => {
    const result = await new ErrorReporter(toasts).run(() =>
      Promise.reject({ code: "database", message: "locked" }),
    );
    expect(result).toBeNull();
    expect(get(toasts.current)?.text).toBe(GENERIC);
    expect(console.error).toHaveBeenCalledWith({ code: "database", message: "locked" });
    await new ErrorReporter(toasts).run(() => Promise.reject({ code: "io", message: "disk" }));
    expect(get(toasts.current)?.text).toBe(GENERIC);
    await new ErrorReporter(toasts).run(() => Promise.reject(new Error("boom")));
    expect(get(toasts.current)?.text).toBe(GENERIC);
  });

  it("still toasts user-facing codes verbatim", async () => {
    await new ErrorReporter(toasts).run(() =>
      Promise.reject({
        code: "project_has_entries",
        message: "It has time entries. Archive it instead.",
      }),
    );
    expect(get(toasts.current)?.text).toBe("It has time entries. Archive it instead.");
  });

  it("attempt routes inline codes to the callback without a toast", async () => {
    const seen: string[] = [];
    const result = await new ErrorReporter(toasts).attempt(
      () => Promise.reject({ code: "duplicate_name", message: "taken" }),
      ["duplicate_name"],
      (m) => seen.push(m),
    );
    expect(result).toBeNull();
    expect(seen).toEqual(["taken"]);
    expect(get(toasts.current)).toBeNull();
  });

  it("attempt toasts failures whose code is not inline, and returns successes", async () => {
    const seen: string[] = [];
    const reporter = new ErrorReporter(toasts);
    expect(
      await reporter.attempt(
        async () => 7,
        ["duplicate_name"],
        (m) => seen.push(m),
      ),
    ).toBe(7);
    await reporter.attempt(
      () => Promise.reject({ code: "database", message: "locked" }),
      ["duplicate_name"],
      (m) => seen.push(m),
    );
    expect(seen).toEqual([]);
    expect(get(toasts.current)?.text).toBe(GENERIC);
  });
});
