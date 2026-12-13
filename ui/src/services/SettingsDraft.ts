import type { SettingsForm } from "../types/generated/SettingsForm";
import type { FieldErrors, PendingChange } from "../types/settings";

/**
 * What the settings form shows: the last stored form, the values the server refused
 * (as typed) and the changes still in flight, in the order they were made.
 */
export class SettingsDraft {
  private stored: SettingsForm | null = null;
  private invalid: Partial<SettingsForm> = {};
  private pending: PendingChange[] = [];
  private messages: FieldErrors = {};

  get form(): SettingsForm | null {
    if (this.stored === null) return null;
    return Object.assign({}, this.stored, this.invalid, ...this.pending.map((p) => p.patch));
  }

  /** The last stored form, without refused or in-flight values. */
  get saved(): SettingsForm | null {
    return this.stored;
  }

  get errors(): FieldErrors {
    return this.messages;
  }

  /** The stored form with `patch` on top: what the next save sends. */
  forSave(patch: Partial<SettingsForm>): SettingsForm | null {
    return this.stored === null ? null : { ...this.stored, ...patch };
  }

  load(form: SettingsForm): void {
    this.stored = form;
    this.invalid = {};
    this.messages = {};
  }

  /** The part of `patch` that differs from what is displayed. */
  changesIn(patch: Partial<SettingsForm>): Partial<SettingsForm> {
    const shown = this.form;
    if (shown === null) return {};
    return Object.fromEntries(
      Object.entries(patch).filter(([key, value]) => shown[key as keyof SettingsForm] !== value),
    );
  }

  begin(patch: Partial<SettingsForm>): PendingChange {
    const change = { patch };
    this.pending = [...this.pending, change];
    return change;
  }

  accept(change: PendingChange, stored: SettingsForm): void {
    this.stored = stored;
    for (const key of Object.keys(change.patch)) {
      delete this.invalid[key as keyof SettingsForm];
      delete this.messages[key as keyof FieldErrors];
    }
    this.finish(change);
  }

  refuse(change: PendingChange, field: keyof FieldErrors, message: string): void {
    this.invalid = { ...this.invalid, ...change.patch };
    this.messages = { ...this.messages, [field]: message };
    this.finish(change);
  }

  finish(change: PendingChange): void {
    this.pending = this.pending.filter((candidate) => candidate !== change);
  }
}
