import type { SettingsField } from "./generated/SettingsField";
import type { SettingsForm } from "./generated/SettingsForm";

/** `yearMonth` is the row the message belongs to; `null` is the add row. `text` is what was typed. */
export type OverrideError = { yearMonth: string | null; message: string; text: string };

/** The message under each refused settings field. */
export type FieldErrors = Partial<Record<SettingsField, string>>;

/** A change sent to the server and not answered yet. */
export type PendingChange = { patch: Partial<SettingsForm> };
