import type { EntryFields } from "../types/generated/EntryFields";

export const RECENT_DAYS_STEP = 14;
export const NO_PROJECT_LABEL = "No project";
export const DEFAULT_FROM = "09:00";
export const DEFAULT_TO = "10:00";
export const EMPTY_DRAFT: EntryFields = {
  description: "",
  project_id: null,
  tag_ids: [],
  billable: true,
};
