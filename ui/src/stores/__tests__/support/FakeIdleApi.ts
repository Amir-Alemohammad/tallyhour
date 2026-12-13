import { vi } from "vitest";
import type { IdleApi } from "../../../types/api";
import type { IdlePromptView } from "../../../types/generated/IdlePromptView";

export class FakeIdleApi implements IdleApi {
  pending = vi.fn<IdleApi["pending"]>().mockResolvedValue(null);
  resolve = vi.fn<IdleApi["resolve"]>();

  static prompt(patch: Partial<IdlePromptView> = {}): IdlePromptView {
    return {
      prompt_id: 1,
      entry_id: 1,
      entry_start_ms: 1_765_270_800_000,
      away_minutes: 12,
      away_label: "12 min",
      since_label: "14:20",
      project_name: "Platform API",
      ...patch,
    };
  }
}
