import { get, writable, type Readable } from "svelte/store";
import type { ImportApi } from "../types/api";
import type { DateOrder } from "../types/generated/DateOrder";
import type { ImportPreview } from "../types/generated/ImportPreview";
import { BusyGuard } from "./BusyGuard";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The Clockify import dialog: the staged file's preview, the order question and the commit. */
export class ImportStore {
  private readonly previewState = writable<ImportPreview | null>(null);
  private readonly guard = new BusyGuard();
  private readonly errors: ErrorReporter;

  readonly preview: Readable<ImportPreview | null> = { subscribe: this.previewState.subscribe };
  readonly busy: Readable<boolean> = this.guard.busy;

  constructor(
    private readonly api: ImportApi,
    private readonly toasts: ToastStore,
    private readonly onimported: () => void,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async pick(): Promise<void> {
    const picked = await this.guard.run(() => this.errors.run(() => this.api.pick()));
    if (!picked.skipped && picked.value) this.previewState.set(picked.value);
  }

  async chooseOrder(order: DateOrder): Promise<void> {
    const preview = await this.guard.run(() => this.errors.run(() => this.api.preview(order)));
    if (!preview.skipped && preview.value) this.previewState.set(preview.value);
  }

  async confirm(): Promise<void> {
    const preview = get(this.previewState);
    if (preview === null || !preview.can_import) return;
    const done = await this.guard.run(() =>
      this.errors.run(() => this.api.commit(preview.date_order)),
    );
    if (done.skipped || done.value === null) return;
    this.toasts.show(done.value.message);
    this.previewState.set(null);
    this.onimported();
  }

  /** Closing while a commit runs would hide its result, so it waits for the commit. */
  async cancel(): Promise<void> {
    if (this.guard.isBusy) return;
    this.previewState.set(null);
    await this.errors.run(() => this.api.cancel());
  }
}
