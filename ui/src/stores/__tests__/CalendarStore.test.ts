import { get } from "svelte/store";
import { beforeEach, describe, expect, it } from "vitest";
import { CalendarFixture } from "../../test/CalendarFixture";
import type { CalendarWeekView } from "../../types/generated/CalendarWeekView";
import { CalendarStore } from "../CalendarStore";
import { ToastStore } from "../ToastStore";
import { FakeCalendarApi } from "./support/FakeCalendarApi";

describe("CalendarStore", () => {
  let api: FakeCalendarApi;
  let toasts: ToastStore;
  let store: CalendarStore;

  beforeEach(() => {
    api = new FakeCalendarApi();
    toasts = new ToastStore();
    store = new CalendarStore(api, toasts);
  });

  it("loads this week once loaded is asked for, and reload waits for load", async () => {
    await store.reload();
    expect(api.week).not.toHaveBeenCalled();
    await store.load();
    expect(api.week).toHaveBeenCalledWith(0);
    expect(get(store.view)?.label).toBe("Dec 7 – Dec 13, 2026");
    await store.reload();
    expect(api.week).toHaveBeenLastCalledWith(0);
  });

  it("shifts by weeks and returns to this week", async () => {
    await store.load();
    await store.shift(-1);
    await store.shift(-1);
    expect(api.week).toHaveBeenLastCalledWith(-2);
    expect(get(store.offset)).toBe(-2);
    await store.thisWeek();
    expect(api.week).toHaveBeenLastCalledWith(0);
    expect(get(store.offset)).toBe(0);
  });

  it("keeps the answer of the last click when answers arrive out of order", async () => {
    await store.load();
    const resolvers = new Map<number, (view: CalendarWeekView) => void>();
    api.week.mockImplementation(
      (offset) => new Promise((resolve) => resolvers.set(offset, resolve)),
    );
    const first = store.shift(1);
    const second = store.shift(1);
    resolvers.get(2)?.(CalendarFixture.week({ offset: 2, label: "Dec 21 – Dec 27, 2026" }));
    await second;
    resolvers.get(1)?.(CalendarFixture.week({ offset: 1, label: "Dec 14 – Dec 20, 2026" }));
    await first;
    expect(get(store.view)?.label).toBe("Dec 21 – Dec 27, 2026");
    expect(get(store.offset)).toBe(2);
  });

  it("a failed fetch toasts, keeps the shown week and restores the offset", async () => {
    await store.load();
    api.week.mockRejectedValueOnce({ code: "database", message: "disk full" });
    await store.shift(1);
    expect(get(store.view)?.offset).toBe(0);
    expect(get(store.offset)).toBe(0);
    expect(get(toasts.current)).not.toBeNull();
    await store.reload();
    expect(api.week).toHaveBeenLastCalledWith(0);
  });

  it("a failure answering after a newer success is ignored", async () => {
    await store.load();
    const settle = new Map<
      number,
      { resolve: (v: CalendarWeekView) => void; reject: (e: unknown) => void }
    >();
    api.week.mockImplementation(
      (offset) => new Promise((resolve, reject) => settle.set(offset, { resolve, reject })),
    );
    const stale = store.shift(1);
    const latest = store.shift(1);
    settle.get(2)?.resolve(CalendarFixture.week({ offset: 2, label: "Dec 21 – Dec 27, 2026" }));
    await latest;
    settle.get(1)?.reject({ code: "database", message: "disk full" });
    await stale;
    expect(get(toasts.current)).toBeNull();
    expect(get(store.view)?.offset).toBe(2);
    expect(get(store.offset)).toBe(2);
  });

  it("queued shifts whose last fetch fails end on the shown week", async () => {
    await store.load();
    const settle = new Map<
      number,
      { resolve: (v: CalendarWeekView) => void; reject: (e: unknown) => void }
    >();
    api.week.mockImplementation(
      (offset) => new Promise((resolve, reject) => settle.set(offset, { resolve, reject })),
    );
    const first = store.shift(1);
    const second = store.shift(1);
    settle.get(1)?.resolve(CalendarFixture.week({ offset: 1, label: "Dec 14 – Dec 20, 2026" }));
    await first;
    settle.get(2)?.reject({ code: "database", message: "disk full" });
    await second;
    expect(get(store.view)?.offset).toBe(0);
    expect(get(store.offset)).toBe(0);
    expect(get(toasts.current)).not.toBeNull();
  });

  it("a failed first fetch without a shown week falls back to this week", async () => {
    api.week.mockRejectedValueOnce({ code: "database", message: "disk full" });
    await store.shift(1);
    expect(get(store.view)).toBeNull();
    expect(get(store.offset)).toBe(0);
  });

  it("shifting or going to this week counts as loaded, so reload refreshes", async () => {
    await store.shift(1);
    api.week.mockClear();
    await store.reload();
    expect(api.week).toHaveBeenCalledWith(1);
    const other = new CalendarStore(api, toasts);
    await other.thisWeek();
    api.week.mockClear();
    await other.reload();
    expect(api.week).toHaveBeenCalledWith(0);
  });
});
