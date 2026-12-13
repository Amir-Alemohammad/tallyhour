import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { ImportService } from "../ImportService";

afterEach(() => clearMocks());

describe("ImportService", () => {
  it("invokes the import commands", async () => {
    const calls = IpcRecorder.start(null);
    const s = new ImportService();
    await s.pick();
    await s.preview("day_first");
    await s.commit(null);
    await s.cancel();
    expect(calls).toEqual([
      ["import_clockify_pick", {}],
      ["import_clockify_preview", { date_order: "day_first" }],
      ["import_clockify_commit", { date_order: null }],
      ["import_clockify_cancel", {}],
    ]);
  });
});
