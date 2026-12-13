import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { EVENTS } from "../../constants/events";
import { installMock } from "../installMock";

describe("installMock hooks", () => {
  afterEach(() => {
    clearMocks();
    delete window.tallyhourMock;
  });

  async function idlePayloads(stopFirst: boolean): Promise<unknown[]> {
    installMock();
    const payloads: unknown[] = [];
    const unlisten = await listen(EVENTS.idlePrompt, (event) => payloads.push(event.payload));
    if (stopFirst) await invoke("stop_timer");
    window.tallyhourMock!.idle();
    await new Promise((resolve) => setTimeout(resolve, 0));
    unlisten();
    return payloads;
  }

  it("emits an idle prompt while the seed timer runs", async () => {
    const payloads = await idlePayloads(false);
    expect(payloads).toHaveLength(1);
    expect(payloads[0]).toMatchObject({ away_label: "12 min" });
  });

  it("emits nothing when no timer runs (R23)", async () => {
    expect(await idlePayloads(true)).toEqual([]);
  });

  it("emits timer-changed after a restore is confirmed", async () => {
    installMock();
    let changed = 0;
    const unlisten = await listen(EVENTS.timerChanged, () => (changed += 1));
    await invoke("restore_pick");
    await invoke("restore_confirm");
    await new Promise((resolve) => setTimeout(resolve, 0));
    unlisten();
    expect(changed).toBe(1);
  });
});
