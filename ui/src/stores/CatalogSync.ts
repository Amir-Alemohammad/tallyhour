import type { Loadable } from "../types/projects";

/** Reloads everything that shows projects or tags after one of them changes. */
export class CatalogSync {
  constructor(
    private readonly catalog: Loadable,
    private readonly tracker: Loadable,
    private readonly onchange: () => void = () => {},
  ) {}

  async refresh(): Promise<void> {
    await Promise.all([this.catalog.load(), this.tracker.load()]);
    this.onchange();
  }
}
