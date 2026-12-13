import { writable, type Readable } from "svelte/store";
import { SettingsDraft, type PendingChange } from "../services/SettingsDraft";
import type { SettingsApi } from "../types/api";
import type { SalaryPreview } from "../types/generated/SalaryPreview";
import type { SettingsForm } from "../types/generated/SettingsForm";
import type { FieldErrors } from "../types/settings";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/**
 * Saves one field at a time: each change shows at once, then goes to the server after the
 * previous one, on top of the last stored form. A refused value keeps its text and message
 * and never blocks the other fields.
 */
export class SettingsStore {
  private readonly draft = new SettingsDraft();
  private readonly reporter: ErrorReporter;
  private readonly formState = writable<SettingsForm | null>(null);
  private readonly errorState = writable<FieldErrors>({});
  private readonly previewState = writable<SalaryPreview | null>(null);
  private readonly pathState = writable("");
  private queue: Promise<void> = Promise.resolve();

  readonly form: Readable<SettingsForm | null> = { subscribe: this.formState.subscribe };
  readonly errors: Readable<FieldErrors> = { subscribe: this.errorState.subscribe };
  readonly preview: Readable<SalaryPreview | null> = { subscribe: this.previewState.subscribe };
  readonly databasePath: Readable<string> = { subscribe: this.pathState.subscribe };

  constructor(
    private readonly api: SettingsApi,
    toasts: ToastStore,
  ) {
    this.reporter = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    const loaded = await this.reporter.run(() =>
      Promise.all([this.api.getSettings(), this.api.salaryPreview(), this.api.databasePath()]),
    );
    if (loaded === null) return;
    const [form, preview, path] = loaded;
    this.draft.load(form);
    this.previewState.set(preview);
    this.pathState.set(path);
    this.publish();
  }

  /** Bound, so it can be handed over as a callback. */
  readonly refreshPreview = async (): Promise<void> => {
    const preview = await this.reporter.run(() => this.api.salaryPreview());
    if (preview !== null) this.previewState.set(preview);
  };

  async change(patch: Partial<SettingsForm>): Promise<void> {
    const changes = this.draft.changesIn(patch);
    if (Object.keys(changes).length === 0) return;
    const change = this.draft.begin(changes);
    this.publish();
    this.queue = this.queue.then(() => this.save(change));
    await this.queue;
  }

  private async save(change: PendingChange): Promise<void> {
    const form = this.draft.forSave(change.patch);
    const result = form && (await this.reporter.run(() => this.api.saveSettings(form)));
    if (!result) {
      this.draft.finish(change);
    } else if (result.error) {
      this.draft.refuse(change, result.error.field, result.error.message);
    } else {
      this.draft.accept(change, result.form);
    }
    this.publish();
    if (result && !result.error) await this.refreshPreview();
  }

  private publish(): void {
    this.formState.set(this.draft.form);
    this.errorState.set({ ...this.draft.errors });
  }
}
