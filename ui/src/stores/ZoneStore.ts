import { writable, type Readable } from "svelte/store";
import { AppClock } from "../services/AppClock";
import { ZoneClock } from "../services/ZoneClock";
import type { ZoneOption } from "../types/generated/ZoneOption";
import type { ZoneView } from "../types/generated/ZoneView";
import type { ZoneApi } from "../types/zone";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The work time zone; every view it receives becomes the app clock's zone. */
export class ZoneStore {
  private readonly viewState = writable<ZoneView | null>(null);
  private readonly optionList = writable<ZoneOption[]>([]);
  private readonly errors: ErrorReporter;

  readonly view: Readable<ZoneView | null> = { subscribe: this.viewState.subscribe };
  readonly options: Readable<ZoneOption[]> = { subscribe: this.optionList.subscribe };

  constructor(
    private readonly api: ZoneApi,
    toasts: ToastStore,
    private readonly onchange: () => void = () => {},
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    await this.errors.run(async () => this.apply(await this.api.getTimeZone()));
  }

  async loadOptions(): Promise<void> {
    await this.errors.run(async () => this.optionList.set(await this.api.listTimeZones()));
  }

  /** `null` picks the system zone. Entries and the week are re-read once the zone is saved. */
  async choose(choice: string | null): Promise<void> {
    const applied = await this.errors.run(async () => {
      this.apply(await this.api.setTimeZone(choice));
      return true;
    });
    if (applied) this.onchange();
  }

  /** Builds the clock first, so a zone the browser rejects leaves the old clock in place. */
  private apply(view: ZoneView): void {
    AppClock.use(new ZoneClock(view.name));
    this.viewState.set(view);
  }
}
