/** Length of the Settings preview's away period; the one place this number is written. */
export const IDLE_PREVIEW_MINUTES = 12;
/** The preview's prompt number: the backend numbers real prompts from 1. */
export const IDLE_PREVIEW_PROMPT_ID = 0;

export const IDLE_TEXT = {
  dialogLabel: "You were away",
  keep: "Keep the time",
  trim: "Remove the idle time and keep going",
  stop: "Remove it and stop the timer",
  preview: "Preview the idle prompt",
  previewProject: "your last project",
  previewAway: `${IDLE_PREVIEW_MINUTES} min`,
} as const;
