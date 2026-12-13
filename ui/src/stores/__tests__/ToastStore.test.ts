import { get } from "svelte/store";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ToastStore } from "../ToastStore";

describe("ToastStore", () => {
  afterEach(() => vi.useRealTimers());

  it("auto-dismisses after 2800 ms, action toasts after 5000 ms, and a new toast restarts the timer", () => {
    vi.useFakeTimers();
    const store = new ToastStore();
    store.show("Entry updated");
    vi.advanceTimersByTime(2799);
    expect(get(store.current)?.text).toBe("Entry updated");
    vi.advanceTimersByTime(1);
    expect(get(store.current)).toBeNull();

    store.show("Entry deleted", { label: "Undo", run: vi.fn() });
    vi.advanceTimersByTime(4999);
    expect(get(store.current)).not.toBeNull();
    vi.advanceTimersByTime(1);
    expect(get(store.current)).toBeNull();

    store.show("Entry deleted", { label: "Undo", run: vi.fn() });
    vi.advanceTimersByTime(3000);
    store.show("Timer started");
    vi.advanceTimersByTime(2000);
    expect(get(store.current)?.text).toBe("Timer started");
  });

  it("dismiss clears the toast and its timer", () => {
    vi.useFakeTimers();
    const store = new ToastStore();
    store.show("Entry added");
    store.dismiss();
    expect(get(store.current)).toBeNull();
    store.show("Timer started");
    vi.advanceTimersByTime(2799);
    expect(get(store.current)?.text).toBe("Timer started");
  });
});
