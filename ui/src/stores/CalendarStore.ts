import { get, writable, type Readable } from "svelte/store";
import type { CalendarApi } from "../types/api";
import type { CalendarWeekView } from "../types/generated/CalendarWeekView";
import type { ShiftDirection } from "../types/reports";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The calendar week on screen; the week offset outlives the screen. */
export class CalendarStore {
  private readonly viewState = writable<CalendarWeekView | null>(null);
  private readonly offsetState = writable(0);
  private readonly errors: ErrorReporter;
  private requestCount = 0;
  private loaded = false;

  readonly view: Readable<CalendarWeekView | null> = { subscribe: this.viewState.subscribe };
  readonly offset: Readable<number> = { subscribe: this.offsetState.subscribe };

  constructor(
    private readonly api: CalendarApi,
    toasts: ToastStore,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    this.loaded = true;
    await this.fetch();
  }

  async reload(): Promise<void> {
    if (this.loaded) await this.fetch();
  }

  shift(direction: ShiftDirection): Promise<void> {
    this.loaded = true;
    this.offsetState.update((offset) => offset + direction);
    return this.fetch();
  }

  thisWeek(): Promise<void> {
    this.loaded = true;
    this.offsetState.set(0);
    return this.fetch();
  }

  /** Latest wins: an answer is applied only if no later fetch has started. */
  private async fetch(): Promise<void> {
    const request = ++this.requestCount;
    const offset = get(this.offsetState);
    await this.errors.run(async () => {
      try {
        const view = await this.api.week(offset);
        if (request === this.requestCount) this.viewState.set(view);
      } catch (failure) {
        if (request !== this.requestCount) return;
        this.keepShownWeek();
        throw failure;
      }
    });
  }

  /** After a failed fetch the offset goes back to the week still on screen, or this week. */
  private keepShownWeek(): void {
    const shown = get(this.viewState);
    this.offsetState.set(shown?.offset ?? 0);
  }
}
