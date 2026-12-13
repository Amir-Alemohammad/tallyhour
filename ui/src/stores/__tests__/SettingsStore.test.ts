import { get, writable } from "svelte/store";
import { beforeEach, describe, expect, it } from "vitest";
import type { PeriodInput } from "../../types/generated/PeriodInput";
import { SettingsStore } from "../SettingsStore";
import { ToastStore } from "../ToastStore";
import { FakeSettingsApi } from "./support/FakeSettingsApi";

describe("SettingsStore", () => {
  let api: FakeSettingsApi;
  let toasts: ToastStore;
  let store: SettingsStore;

  beforeEach(() => {
    api = new FakeSettingsApi();
    toasts = new ToastStore();
    store = new SettingsStore(api, toasts);
  });

  it("load fills the form, the preview and the database path", async () => {
    await store.load();
    expect(get(store.form)).toEqual(FakeSettingsApi.form());
    expect(get(store.preview)).toEqual(FakeSettingsApi.preview());
    expect(get(store.databasePath)).toBe("/data/tallyhour.db");
  });

  it("asks for the preview of the Reports period", async () => {
    const nov = { start: "2026-11-01", end: "2026-11-30" };
    const period = writable<PeriodInput | null>(null);
    const followed = new SettingsStore(api, toasts, period);
    await followed.load();
    expect(api.salaryPreview).toHaveBeenLastCalledWith(null);
    period.set(nov);
    await followed.refreshPreview();
    expect(api.salaryPreview).toHaveBeenLastCalledWith(nov);
  });

  it("a failed preview does not block the form", async () => {
    api.salaryPreview.mockRejectedValueOnce({ code: "database", message: "boom" });
    await store.load();
    expect(get(store.form)).toEqual(FakeSettingsApi.form());
    expect(get(store.databasePath)).toBe("/data/tallyhour.db");
    expect(get(store.preview)).toBeNull();
  });

  it("two quick changes both persist without flashing back", async () => {
    await store.load();
    const seen: (string | undefined)[] = [];
    store.form.subscribe((form) => seen.push(form?.amount));
    const a = store.change({ deduct_missing: false });
    const b = store.change({ amount: "3000" });
    expect(get(store.form)?.deduct_missing).toBe(false);
    await Promise.all([a, b]);
    expect(api.saveSettings).toHaveBeenCalledTimes(2);
    expect(api.saveSettings.mock.calls[1][0]).toMatchObject({
      deduct_missing: false,
      amount: "3000",
    });
    expect(get(store.form)).toMatchObject({ deduct_missing: false, amount: "3000" });
    expect(seen).toContain("3000");
    expect(seen.slice(seen.indexOf("3000"))).not.toContain("2600");
  });

  it("two quick changes to one field never show the older saved value", async () => {
    await store.load();
    const seen: (string | undefined)[] = [];
    store.form.subscribe((form) => seen.push(form?.pay_mode));
    const a = store.change({ pay_mode: "hourly" });
    const b = store.change({ pay_mode: "monthly" });
    await Promise.all([a, b]);
    const shown = seen.filter((mode, i) => mode !== seen[i - 1]);
    expect(shown).toEqual(["monthly", "hourly", "monthly"]);
    expect(get(store.form)?.pay_mode).toBe("monthly");
    expect(get(store.form)).toEqual(FakeSettingsApi.form({ pay_mode: "monthly" }));
  });

  it("a refused amount keeps its text and message, and other fields still save", async () => {
    await store.load();
    await store.change({ amount: "2,600" });
    expect(get(store.form)?.amount).toBe("2,600");
    expect(get(store.errors)).toEqual({ amount: "Enter a number like 2600 or 18.50" });
    await store.change({ your_name: "Sam" });
    expect(api.saveSettings).toHaveBeenLastCalledWith(
      expect.objectContaining({ amount: "2600", your_name: "Sam" }),
    );
    expect(get(store.errors).amount).toBeDefined();
    expect(get(store.form)?.amount).toBe("2,600");
    await store.change({ amount: "2700" });
    expect(get(store.errors)).toEqual({});
  });

  it("a second refused field keeps the first one's message", async () => {
    await store.load();
    await store.change({ amount: "2,600" });
    api.saveSettings.mockResolvedValueOnce({
      form: FakeSettingsApi.form(),
      error: { field: "required_hours", message: "Enter whole hours from 1 to 744" },
    });
    await store.change({ required_hours: "abc" });
    expect(get(store.errors)).toEqual({
      amount: "Enter a number like 2600 or 18.50",
      required_hours: "Enter whole hours from 1 to 744",
    });
  });

  it("refreshes the preview after a save, not after a refusal", async () => {
    await store.load();
    expect(api.salaryPreview).toHaveBeenCalledTimes(1);
    await store.change({ rounding: "15" });
    expect(api.salaryPreview).toHaveBeenCalledTimes(2);
    await store.change({ amount: "x,y" });
    expect(api.salaryPreview).toHaveBeenCalledTimes(2);
  });

  it("ignores a change that equals the displayed value", async () => {
    await store.load();
    await store.change({ reminder_time: "09:30" });
    expect(api.saveSettings).not.toHaveBeenCalled();
    expect(api.salaryPreview).toHaveBeenCalledTimes(1);
  });

  it("shows the stored form of an accepted value", async () => {
    await store.load();
    api.saveSettings.mockImplementationOnce(async (form) => ({
      form: { ...form, amount: "2600.5" },
      error: null,
    }));
    await store.change({ amount: "2600.50" });
    expect(get(store.form)?.amount).toBe("2600.5");
  });

  it("toasts a failed save and drops the optimistic value", async () => {
    await store.load();
    api.saveSettings.mockRejectedValueOnce({ code: "invalid_input", message: "Disk is full" });
    await store.change({ your_name: "Sam" });
    expect(get(toasts.current)?.text).toBe("Disk is full");
    expect(get(store.form)?.your_name).toBe("");
  });

  it("refreshPreview works when detached from the store", async () => {
    await store.load();
    const { refreshPreview } = store;
    await refreshPreview();
    expect(api.salaryPreview).toHaveBeenCalledTimes(2);
  });
});
