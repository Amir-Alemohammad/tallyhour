import { listen } from "@tauri-apps/api/event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { EVENTS } from "../../constants/events";
import { BackendEvents } from "../BackendEvents";

vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn() }));

describe("BackendEvents", () => {
  const unlisten = vi.fn<() => void>();

  beforeEach(() => {
    vi.mocked(listen).mockReset().mockResolvedValue(unlisten);
  });

  it("hands the event payload to the handler", async () => {
    const handler = vi.fn();
    await new BackendEvents().listen(EVENTS.idlePrompt, handler);
    const [name, forward] = vi.mocked(listen).mock.calls[0];
    expect(name).toBe("idle-prompt");
    forward({ event: name, id: 1, payload: { away_label: "12 min" } });
    expect(handler).toHaveBeenCalledWith({ away_label: "12 min" });
  });

  it("resolves to the real unlisten", async () => {
    const stop = await new BackendEvents().listen(EVENTS.timerChanged, vi.fn());
    expect(stop).toBe(unlisten);
  });
});
