import { get, writable, type Readable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import type { BackupApi } from "../types/api";
import type { RestorePreview } from "../types/generated/RestorePreview";
import { BusyGuard } from "./BusyGuard";
import { ErrorReporter } from "./ErrorReporter";
import { GuardedValue } from "./GuardedValue";
import type { ToastStore } from "./ToastStore";

/** Backing up the data and the restore dialog (preview, confirm, cancel). */
export class BackupStore {
  private readonly restoreState = writable<RestorePreview | null>(null);
  private readonly guard = new BusyGuard();
  private readonly errors: ErrorReporter;

  readonly restore: Readable<RestorePreview | null> = { subscribe: this.restoreState.subscribe };
  readonly busy: Readable<boolean> = this.guard.busy;

  constructor(
    private readonly api: BackupApi,
    private readonly toasts: ToastStore,
    private readonly onrestored: () => void,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async save(): Promise<void> {
    const saved = GuardedValue.of(
      await this.guard.run(() => this.errors.run(() => this.api.save())),
    );
    if (saved) this.toasts.show(MESSAGES.exportSaved(saved.file_name));
  }

  async pickRestore(): Promise<void> {
    const picked = GuardedValue.of(
      await this.guard.run(() => this.errors.run(() => this.api.pickRestore())),
    );
    if (picked) this.restoreState.set(picked);
  }

  /** Success or failure, the dialog closes: Rust has already cleared its staging. */
  async confirmRestore(): Promise<void> {
    if (get(this.restoreState) === null) return;
    const done = await this.guard.run(() => this.errors.run(() => this.api.confirmRestore()));
    if (done.skipped) return;
    this.restoreState.set(null);
    if (done.value === null) return;
    this.toasts.show(done.value.message);
    this.onrestored();
  }

  /** Closing while a restore runs would hide its result, so it waits for the restore. */
  async cancelRestore(): Promise<void> {
    if (this.guard.isBusy) return;
    this.restoreState.set(null);
    await this.errors.run(() => this.api.cancelRestore());
  }
}
