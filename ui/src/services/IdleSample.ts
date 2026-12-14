import { IDLE_PREVIEW_MINUTES, IDLE_PREVIEW_PROMPT_ID, IDLE_TEXT } from "../constants/idle";
import { MS_PER_MINUTE } from "../constants/time";
import type { EntryView } from "../types/generated/EntryView";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import { AppClock } from "./AppClock";

/**
 * The Settings preview's idle prompt. Rust builds the real one; this duplicates its copy rules
 * for the preview only (the same sanctioned duplicate as ruling F12).
 */
export class IdleSample {
  static preview(nowMs: number, running: EntryView | null): IdlePromptView {
    return {
      prompt_id: IDLE_PREVIEW_PROMPT_ID,
      entry_id: running?.id ?? 0,
      entry_start_ms: running?.start_utc_ms ?? 0,
      away_minutes: IDLE_PREVIEW_MINUTES,
      away_label: IDLE_TEXT.previewAway,
      since_label: AppClock.current().clock(nowMs - IDLE_PREVIEW_MINUTES * MS_PER_MINUTE),
      project_name: running?.project_name ?? IDLE_TEXT.previewProject,
    };
  }
}
