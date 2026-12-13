import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { BackupService } from "../BackupService";

afterEach(() => clearMocks());

describe("BackupService", () => {
  it("invokes the backup and restore commands", async () => {
    const calls = IpcRecorder.start(null);
    const s = new BackupService();
    await s.save();
    await s.pickRestore();
    await s.confirmRestore();
    await s.cancelRestore();
    expect(calls).toEqual([
      ["backup_save", {}],
      ["restore_pick", {}],
      ["restore_confirm", {}],
      ["restore_cancel", {}],
    ]);
  });
});
