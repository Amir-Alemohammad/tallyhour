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
  let wiring: EventWiring;

  beforeEach(() => {
    events = new FakeEventsApi();
    timer = new TimerSync({ load: async () => {} }, { reload: () => {} });
    vi.spyOn(timer, "refresh").mockResolvedValue(undefined);
    idle = new IdleStore(new FakeIdleApi(), new ToastStore(), () => {});
    wiring = new EventWiring(events, timer, idle);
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
});
