import { get, writable, type Readable } from "svelte/store";
import type { ImportApi } from "../types/api";
import type { DateOrder } from "../types/generated/DateOrder";
import type { ImportDone } from "../types/generated/ImportDone";
import type { ImportPreview } from "../types/generated/ImportPreview";
import { BusyGuard } from "./BusyGuard";
import { ErrorReporter } from "./ErrorReporter";
import { GuardedValue } from "./GuardedValue";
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
    const picked = GuardedValue.of(
      await this.guard.run(() => this.errors.run(() => this.api.pick())),
    );
    if (picked) this.previewState.set(picked);
  }

  async chooseOrder(order: DateOrder): Promise<void> {
    const preview = GuardedValue.of(
      await this.guard.run(() => this.errors.run(() => this.api.preview(order))),
    );
    if (preview) this.previewState.set(preview);
  }

  async confirm(): Promise<void> {
    const preview = get(this.previewState);
    if (preview === null || !preview.can_import) return;
    const done = GuardedValue.of(
      await this.guard.run(() => this.commitOrRefresh(preview.date_order)),
    );
    if (done === null) return;
    this.toasts.show(done.message);
    this.previewState.set(null);
    this.onimported();
  }

  /** A refused or failed commit toasts, then fetches the preview again so it is not stale. */
  private async commitOrRefresh(order: DateOrder | null): Promise<ImportDone | null> {
    const done = await this.errors.run(() => this.api.commit(order));
    if (done === null && order !== null) await this.refresh(order);
    return done;
  }

  /** Re-fetches the preview in `order`; on failure the old preview and the commit's toast stay. */
  private async refresh(order: DateOrder): Promise<void> {
    try {
      this.previewState.set(await this.api.preview(order));
    } catch {
      // The commit's toast already explains the failure.
    }
  }

  /** Closing while a commit runs would hide its result, so it waits for the commit. */
  async cancel(): Promise<void> {
    if (this.guard.isBusy) return;
    this.previewState.set(null);
    await this.errors.run(() => this.api.cancel());
  }
}
