import { COMMANDS } from "../constants/commands";
import type { ImportApi } from "../types/api";
import type { DateOrder } from "../types/generated/DateOrder";
import type { ImportDone } from "../types/generated/ImportDone";
import type { ImportPreview } from "../types/generated/ImportPreview";
import { TauriBridge } from "./TauriBridge";

export class ImportService implements ImportApi {
  pick(): Promise<ImportPreview | null> {
    return TauriBridge.invoke(COMMANDS.importClockifyPick, {});
  }
  preview(order: DateOrder): Promise<ImportPreview> {
    return TauriBridge.invoke(COMMANDS.importClockifyPreview, { date_order: order });
  }
  commit(order: DateOrder | null): Promise<ImportDone> {
    return TauriBridge.invoke(COMMANDS.importClockifyCommit, { date_order: order });
  }
  cancel(): Promise<void> {
    return TauriBridge.invoke(COMMANDS.importClockifyCancel, {});
  }
}
