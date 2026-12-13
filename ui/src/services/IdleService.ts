import { COMMANDS } from "../constants/commands";
import type { IdleApi } from "../types/api";
import type { EntryView } from "../types/generated/EntryView";
import type { IdleChoice } from "../types/generated/IdleChoice";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import { TauriBridge } from "./TauriBridge";

export class IdleService implements IdleApi {
  pending(): Promise<IdlePromptView | null> {
    return TauriBridge.invoke(COMMANDS.pendingIdle);
  }
  resolve(promptId: number, choice: IdleChoice): Promise<EntryView | null> {
    return TauriBridge.invoke(COMMANDS.resolveIdle, { prompt_id: promptId, choice });
  }
}
