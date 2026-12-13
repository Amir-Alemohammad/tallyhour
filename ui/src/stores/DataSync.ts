import type { Loadable } from "../types/projects";
import type { ErrorReporter } from "./ErrorReporter";

/**
 * What a restore reloads on top of the `timer-changed` event: the stores Rust does not push
 * (catalog, settings, theme, overrides). The tracker, the views and the idle prompt are not
 * listed: `EventWiring` already reloads them on that event, and a second reload would only race it.
 * A part that fails is reported and never stops the others, so `refresh` does not reject.
 */
export class DataSync {
  constructor(
    private readonly parts: Loadable[],
    private readonly errors: ErrorReporter,
  ) {}

  async refresh(): Promise<void> {
    await Promise.all(this.parts.map((part) => this.errors.run(() => part.load())));
  }
}
