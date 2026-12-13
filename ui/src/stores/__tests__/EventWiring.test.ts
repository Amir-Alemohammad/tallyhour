import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { EventWiring } from "../EventWiring";
import { IdleStore } from "../IdleStore";
import { TimerSync } from "../TimerSync";
import { ToastStore } from "../ToastStore";
import { FakeEventsApi } from "./support/FakeEventsApi";
import { FakeIdleApi } from "./support/FakeIdleApi";

describe("EventWiring", () => {
  let events: FakeEventsApi;
  let timer: TimerSync;
  let idle: IdleStore;
  let idleApi: FakeIdleApi;
  let toasts: ToastStore;
  let wiring: EventWiring;

  beforeEach(() => {
    events = new FakeEventsApi();
    timer = new TimerSync({ load: async () => {} }, { reload: () => {} });
    vi.spyOn(timer, "refresh").mockResolvedValue(undefined);
    toasts = new ToastStore();
    idleApi = new FakeIdleApi();
    idle = new IdleStore(idleApi, toasts, () => {});
    wiring = new EventWiring(events, timer, idle, toasts);
  });

  it("routes backend events and stops listening", async () => {
    const stop = await wiring.start();
    events.emit("timer-changed", null);
    expect(timer.refresh).toHaveBeenCalledTimes(1);
    events.emit("idle-prompt", FakeIdleApi.prompt());
    expect(get(idle.prompt)?.project_name).toBe("Platform API");
    stop();
    expect(events.unlisteners).toHaveLength(2);
    expect(events.unlisteners.every((unlisten) => unlisten.mock.calls.length === 1)).toBe(true);
  });

  it("timer-changed re-reads the idle prompt and closes a dialog that is no longer pending", async () => {
    await wiring.start();
    idle.show(FakeIdleApi.prompt());
    events.emit("timer-changed", null);
    await vi.waitFor(() => expect(get(idle.prompt)).toBeNull());
    expect(idleApi.pending).toHaveBeenCalledTimes(1);
  });

  it("unlistens the first listener when the second cannot be registered", async () => {
    events.listen.mockImplementationOnce(async () => {
      const unlisten = vi.fn<() => void>();
      events.unlisteners.push(unlisten);
      return unlisten;
    });
    events.listen.mockRejectedValueOnce(new Error("listen failed"));
    await expect(wiring.start()).rejects.toThrow("listen failed");
    expect(events.unlisteners).toHaveLength(1);
    expect(events.unlisteners[0]).toHaveBeenCalledTimes(1);
  });

  it("watch reports a start failure and its stop is a safe no-op", async () => {
    events.listen.mockRejectedValueOnce({ code: "invalid_input", message: "listen failed" });
    const stop = wiring.watch();
    await vi.waitFor(() => expect(get(toasts.current)?.text).toBe("listen failed"));
    expect(() => stop()).not.toThrow();
  });

  it("watch stopped before start resolves unlistens both once it does", async () => {
    const stop = wiring.watch();
    stop();
    await vi.waitFor(() => expect(events.unlisteners).toHaveLength(2));
    await vi.waitFor(() =>
      expect(events.unlisteners.every((unlisten) => unlisten.mock.calls.length === 1)).toBe(true),
    );
  });

  it("watch stopped after start resolves unlistens both", async () => {
    const stop = wiring.watch();
    await vi.waitFor(() => expect(events.unlisteners).toHaveLength(2));
    stop();
    await vi.waitFor(() =>
      expect(events.unlisteners.every((unlisten) => unlisten.mock.calls.length === 1)).toBe(true),
    );
  });

  it("watch's stop does nothing the second time", async () => {
    const stop = wiring.watch();
    await vi.waitFor(() => expect(events.unlisteners).toHaveLength(2));
    stop();
    stop();
    await vi.waitFor(() => expect(events.unlisteners[0]).toHaveBeenCalledTimes(1));
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(events.unlisteners.every((unlisten) => unlisten.mock.calls.length === 1)).toBe(true);
  });
});
