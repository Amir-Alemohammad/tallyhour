import { vi } from "vitest";
import type { TagsApi } from "../../../types/api";
import type { TagRowView } from "../../../types/generated/TagRowView";

export class FakeTagsApi implements TagsApi {
  listRows = vi.fn<TagsApi["listRows"]>().mockResolvedValue([FakeTagsApi.row()]);
  remove = vi.fn<TagsApi["remove"]>().mockResolvedValue(undefined);

  static row(patch: Partial<TagRowView> = {}): TagRowView {
    return { id: 7, name: "team", entry_count: 2, ...patch };
  }
}
