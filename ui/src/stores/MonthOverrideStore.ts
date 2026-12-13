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
  private readonly pendingState = writable<Record<string, string>>({});
  private readonly reporter: ErrorReporter;

  readonly rows: Readable<MonthOverrideView[]> = { subscribe: this.rowList.subscribe };
  /** Hours typed into a row and not answered yet, by month. */
  readonly pending: Readable<Record<string, string>> = { subscribe: this.pendingState.subscribe };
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

  /** Clears the error only when it belongs to `yearMonth` (null is the add row). */
  clearError(yearMonth: string | null): void {
    this.errorState.update((error) => (error?.yearMonth === yearMonth ? null : error));
  }

  async add(yearMonth: string, hours: string): Promise<boolean> {
    return this.mutate(null, hours, () => this.api.set(yearMonth, hours));
  }

  async setHours(yearMonth: string, hours: string): Promise<boolean> {
    this.pendingState.update((pending) => ({ ...pending, [yearMonth]: hours }));
    try {
      return await this.mutate(yearMonth, hours, () => this.api.set(yearMonth, hours));
    } finally {
      this.pendingState.update((pending) =>
        Object.fromEntries(Object.entries(pending).filter(([month]) => month !== yearMonth)),
      );
    }
  }

  async remove(yearMonth: string): Promise<boolean> {
    return this.mutate(yearMonth, "", () => this.api.remove(yearMonth));
  }

  /** Replaces the rows with the answer; a refused value is shown on `yearMonth`'s row. */
  private async mutate(
    yearMonth: string | null,
    text: string,
    action: () => Promise<MonthOverrideView[]>,
  ): Promise<boolean> {
    const rows = await this.reporter.attempt(action, OVERRIDE_INLINE_ERROR_CODES, (message) =>
      this.errorState.set({ yearMonth, message, text }),
    );
    if (rows === null) return false;
    this.rowList.set(rows);
    this.errorState.set(null);
    this.onchange();
    return true;
  }
}
