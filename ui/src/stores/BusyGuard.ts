import { get, writable, type Readable } from "svelte/store";

/** One action at a time: a second `run` while one is in flight does not start. */
export class BusyGuard {
  private readonly state = writable(false);

  readonly busy: Readable<boolean> = { subscribe: this.state.subscribe };

  get isBusy(): boolean {
    return get(this.state);
  }

  /** Resolves to the action's result, or `null` when it did not run. */
  async run<T>(action: () => Promise<T | null>): Promise<T | null> {
    if (this.isBusy) return null;
    this.state.set(true);
    try {
      return await action();
    } finally {
      this.state.set(false);
    }
  }
}
