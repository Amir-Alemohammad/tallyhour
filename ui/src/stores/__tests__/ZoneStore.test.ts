import { get } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { AppClock } from "../../services/AppClock";
import { ZoneClock } from "../../services/ZoneClock";
import { ClockScope } from "../../test/ClockScope";
import { ToastStore } from "../ToastStore";
import { ZoneStore } from "../ZoneStore";
import { FakeZoneApi } from "./support/FakeZoneApi";

describe("ZoneStore", () => {
  const scope = new ClockScope();
  let api: FakeZoneApi;
  let toasts: ToastStore;
  let onchange: ReturnType<typeof vi.fn<() => void>>;
  let store: ZoneStore;

  beforeEach(() => {
    scope.enter();
    api = new FakeZoneApi();
    toasts = new ToastStore();
    onchange = vi.fn<() => void>();
    store = new ZoneStore(api, toasts, onchange);
  });
  afterEach(() => scope.leave());

  it("load sets AppClock", async () => {
    api.getTimeZone.mockResolvedValue(FakeZoneApi.view("Asia/Tehran", "Asia/Tehran"));
    await store.load();
    expect(get(store.view)?.name).toBe("Asia/Tehran");
    expect(AppClock.current().isoDate(Date.parse("2026-11-30T22:45:00Z"))).toBe("2026-12-01");
  });

  it("the first load does not announce a change", async () => {
    await store.load();
    expect(onchange).not.toHaveBeenCalled();
  });

  it("a reload that finds another zone announces it, as after a restore", async () => {
    await store.load();
    api.getTimeZone.mockResolvedValue(FakeZoneApi.view("Asia/Tehran", "Asia/Tehran"));
    await store.load();
    expect(AppClock.current().clock(Date.parse("2026-11-30T22:45:00Z"))).toBe("02:15");
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("a reload that finds the same zone stays quiet", async () => {
    await store.load();
    await store.load();
    expect(onchange).not.toHaveBeenCalled();
  });

  it("the system zone uses the browser's zone, whatever name Rust reports", async () => {
    api.getTimeZone.mockResolvedValue(FakeZoneApi.view("Asia/Tehran"));
    await store.load();
    const ms = Date.parse("2026-11-30T22:45:00Z");
    expect(get(store.view)?.name).toBe("Asia/Tehran");
    expect(AppClock.current().clock(ms)).toBe(ZoneClock.browser().clock(ms));
  });

  it("loadOptions fills the option list", async () => {
    api.listTimeZones.mockResolvedValue([{ name: "UTC", label: "UTC (UTC+00:00)" }]);
    await store.loadOptions();
    expect(get(store.options)).toHaveLength(1);
  });

  it("choose calls api and reloads views", async () => {
    await store.choose("Asia/Tehran");
    expect(api.setTimeZone).toHaveBeenCalledWith("Asia/Tehran");
    expect(AppClock.current().clock(Date.parse("2026-11-30T22:45:00Z"))).toBe("02:15");
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("choose failure toasts and keeps the old zone", async () => {
    await store.load();
    const before = AppClock.current();
    api.setTimeZone.mockRejectedValue({ code: "invalid_time_zone", message: "Unknown zone" });
    await store.choose("Nope/Nowhere");
    expect(get(toasts.current)?.text).toBe("Unknown zone");
    expect(AppClock.current()).toBe(before);
    expect(onchange).not.toHaveBeenCalled();
  });

  it("choose keeps the old clock and toasts when the browser rejects the saved zone", async () => {
    await store.load();
    const before = AppClock.current();
    api.setTimeZone.mockResolvedValue(FakeZoneApi.view("Not/AZone", "Not/AZone"));
    await store.choose("Not/AZone");
    expect(get(toasts.current)).not.toBeNull();
    expect(AppClock.current()).toBe(before);
    expect(get(store.view)?.name).toBe("Europe/Madrid");
    expect(onchange).not.toHaveBeenCalled();
  });
});
