import { get, writable, type Readable } from "svelte/store";
import type { Guarded } from "../types/busy";

/** One action at a time: a second `run` while one is in flight does not start. */
export class BusyGuard {
  private readonly state = writable(false);

  readonly busy: Readable<boolean> = { subscribe: this.state.subscribe };

  get isBusy(): boolean {
    return get(this.state);
  }

  /** Resolves to `{ skipped: true }` when another action runs, else to the action's value. */
  async run<T>(action: () => Promise<T | null>): Promise<Guarded<T>> {
    if (this.isBusy) return { skipped: true };
    this.state.set(true);
    try {
      return { skipped: false, value: await action() };
    } finally {
      this.state.set(false);
    }
  }
}
