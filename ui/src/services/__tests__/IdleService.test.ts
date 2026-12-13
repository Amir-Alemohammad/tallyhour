import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { IdleService } from "../IdleService";

afterEach(() => clearMocks());

describe("IdleService", () => {
  it("asks for the pending prompt and resolves a choice", async () => {
    const calls = IpcRecorder.start(null);
    await new IdleService().pending();
    await new IdleService().resolve(4, "trim");
    expect(calls).toEqual([
      ["pending_idle", {}],
      ["resolve_idle", { prompt_id: 4, choice: "trim" }],
    ]);
  });
});
