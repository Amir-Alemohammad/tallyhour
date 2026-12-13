import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { MonthOverrideStore } from "../MonthOverrideStore";
import { ToastStore } from "../ToastStore";
import { FakeMonthOverrideApi } from "./support/FakeMonthOverrideApi";

describe("MonthOverrideStore", () => {
  let api: FakeMonthOverrideApi;
  let toasts: ToastStore;
  let onchange: Mock<() => void>;
  let store: MonthOverrideStore;

  beforeEach(async () => {
    api = new FakeMonthOverrideApi();
    toasts = new ToastStore();
    onchange = vi.fn();
    store = new MonthOverrideStore(api, toasts, onchange);
    await store.load();
  });

  it("add replaces the rows and notifies; a refusal stays inline", async () => {
    expect(await store.add("2026-11", "120")).toBe(true);
    expect(get(store.rows)).toEqual([{ year_month: "2026-11", hours: 120 }]);
    expect(onchange).toHaveBeenCalledTimes(1);
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    expect(await store.add("2026-12", "800")).toBe(false);
    expect(get(store.error)).toEqual({
      yearMonth: null,
      message: "Enter whole hours from 0 to 744",
      text: "800",
    });
    expect(get(toasts.current)).toBeNull();
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("setHours errors belong to their row and clear on success", async () => {
    await store.add("2026-11", "120");
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    await store.setHours("2026-11", "abc");
    expect(get(store.error)).toEqual({
      yearMonth: "2026-11",
      message: "Enter whole hours from 0 to 744",
      text: "abc",
    });
    await store.setHours("2026-11", "100");
    expect(get(store.error)).toBeNull();
    expect(get(store.rows)).toEqual([{ year_month: "2026-11", hours: 100 }]);
  });

  it("setHours and remove report success; clearError leaves other rows' errors", async () => {
    expect(await store.setHours("2026-11", "120")).toBe(true);
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    expect(await store.setHours("2026-11", "999")).toBe(false);
    store.clearError(null);
    expect(get(store.error)).toEqual({
      yearMonth: "2026-11",
      message: "Enter whole hours from 0 to 744",
      text: "999",
    });
    store.clearError("2026-11");
    expect(get(store.error)).toBeNull();
    expect(await store.remove("2026-11")).toBe(true);
  });

  it("remove replaces the rows and notifies", async () => {
    await store.add("2026-11", "120");
    await store.remove("2026-11");
    expect(get(store.rows)).toEqual([]);
    expect(onchange).toHaveBeenCalledTimes(2);
  });

  it("toasts a failure that is not invalid input", async () => {
    api.remove.mockRejectedValueOnce(new Error("boom"));
    await store.remove("2026-11");
    expect(get(toasts.current)).not.toBeNull();
    expect(onchange).not.toHaveBeenCalled();
  });
});
