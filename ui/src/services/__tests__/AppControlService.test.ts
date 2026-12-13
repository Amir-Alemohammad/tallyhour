import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { AppControlService } from "../AppControlService";

afterEach(() => clearMocks());

describe("AppControlService", () => {
  it("quits through the backend", async () => {
    const calls = IpcRecorder.start(null);
    await new AppControlService().quit();
    expect(calls).toEqual([["quit_app", {}]]);
  });
});
