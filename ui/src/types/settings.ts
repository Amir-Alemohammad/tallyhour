import type { SettingsField } from "./generated/SettingsField";

/** `yearMonth` is the row the message belongs to; `null` is the add row. */
export type OverrideError = { yearMonth: string | null; message: string };

/** The message under each refused settings field. */
export type FieldErrors = Partial<Record<SettingsField, string>>;
