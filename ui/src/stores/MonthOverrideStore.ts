import { writable, type Readable } from "svelte/store";
import { OVERRIDE_INLINE_ERROR_CODES } from "../constants/errors";
import { ErrorReporter } from "./ErrorReporter";
import type { MonthOverrideApi } from "../types/api";
import type { MonthOverrideView } from "../types/generated/MonthOverrideView";
import type { OverrideError } from "../types/settings";
import type { ToastStore } from "./ToastStore";

export class MonthOverrideStore {
  private readonly rowList = writable<MonthOverrideView[]>([]);
  private readonly errorState = writable<OverrideError | null>(null);
  private readonly reporter: ErrorReporter;

  readonly rows: Readable<MonthOverrideView[]> = { subscribe: this.rowList.subscribe };
  readonly error: Readable<OverrideError | null> = { subscribe: this.errorState.subscribe };

  constructor(
    private readonly api: MonthOverrideApi,
    toasts: ToastStore,
    private readonly onchange: () => void,
  ) {
    this.reporter = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    const rows = await this.reporter.run(() => this.api.list());
    if (rows !== null) this.rowList.set(rows);
  }

  clearError(): void {
    this.errorState.set(null);
  }

  async add(yearMonth: string, hours: string): Promise<boolean> {
    return this.mutate(null, () => this.api.set(yearMonth, hours));
  }

  async setHours(yearMonth: string, hours: string): Promise<void> {
    await this.mutate(yearMonth, () => this.api.set(yearMonth, hours));
  }

  async remove(yearMonth: string): Promise<void> {
    await this.mutate(yearMonth, () => this.api.remove(yearMonth));
  }

  /** Replaces the rows with the answer; a refused value is shown on `yearMonth`'s row. */
  private async mutate(
    yearMonth: string | null,
    action: () => Promise<MonthOverrideView[]>,
  ): Promise<boolean> {
    const rows = await this.reporter.attempt(action, OVERRIDE_INLINE_ERROR_CODES, (message) =>
      this.errorState.set({ yearMonth, message }),
    );
    if (rows === null) return false;
    this.rowList.set(rows);
    this.errorState.set(null);
    this.onchange();
    return true;
  }
}
