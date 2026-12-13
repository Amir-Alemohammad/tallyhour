import { COMMANDS } from "../constants/commands";
import type { TagsApi } from "../types/api";
import type { TagRowView } from "../types/generated/TagRowView";
import { TauriBridge } from "./TauriBridge";

export class TagsService implements TagsApi {
  listRows(): Promise<TagRowView[]> {
    return TauriBridge.invoke(COMMANDS.listTagRows);
  }
  remove(id: number): Promise<void> {
    return TauriBridge.invoke(COMMANDS.deleteTag, { id });
  }
}
