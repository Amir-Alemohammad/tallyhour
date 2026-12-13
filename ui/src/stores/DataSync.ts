import type { Loadable } from "../types/projects";

/**
 * What a restore reloads on top of the `timer-changed` event: the stores Rust does not push
 * (catalog, settings, theme, overrides). The tracker, the views and the idle prompt are not
 * listed: `EventWiring` already reloads them on that event, and a second reload would only race it.
 */
export class DataSync {
  constructor(private readonly parts: Loadable[]) {}

  async refresh(): Promise<void> {
    const results = await Promise.allSettled(this.parts.map((part) => part.load()));
    for (const result of results) {
      if (result.status === "rejected") console.error(result.reason);
    }
  }
}
