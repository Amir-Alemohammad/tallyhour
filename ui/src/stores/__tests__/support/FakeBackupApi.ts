import { vi } from "vitest";
import { DataFixture } from "../../../test/DataFixture";
import type { BackupApi } from "../../../types/api";

export class FakeBackupApi implements BackupApi {
  save = vi.fn<BackupApi["save"]>().mockResolvedValue({
    file_name: "tallyhour-backup-2026-12-13.json",
    path: "/home/u/tallyhour-backup-2026-12-13.json",
  });
  pickRestore = vi.fn<BackupApi["pickRestore"]>().mockResolvedValue(DataFixture.restorePreview());
  confirmRestore = vi
    .fn<BackupApi["confirmRestore"]>()
    .mockResolvedValue(DataFixture.restoreDone());
  cancelRestore = vi.fn<BackupApi["cancelRestore"]>().mockResolvedValue(undefined);
}
