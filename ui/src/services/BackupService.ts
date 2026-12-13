import { COMMANDS } from "../constants/commands";
import type { BackupApi } from "../types/api";
import type { ExportSaved } from "../types/generated/ExportSaved";
import type { RestoreDone } from "../types/generated/RestoreDone";
import type { RestorePreview } from "../types/generated/RestorePreview";
import { TauriBridge } from "./TauriBridge";

export class BackupService implements BackupApi {
  save(): Promise<ExportSaved | null> {
    return TauriBridge.invoke(COMMANDS.backupSave, {});
  }
  pickRestore(): Promise<RestorePreview | null> {
    return TauriBridge.invoke(COMMANDS.restorePick, {});
  }
  confirmRestore(): Promise<RestoreDone> {
    return TauriBridge.invoke(COMMANDS.restoreConfirm, {});
  }
  cancelRestore(): Promise<void> {
    return TauriBridge.invoke(COMMANDS.restoreCancel, {});
  }
}
