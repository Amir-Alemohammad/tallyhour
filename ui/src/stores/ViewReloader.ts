import type { Reloadable } from "../types/reload";

/** Refreshes every view that shows entries; each view reports its own errors. */
export class ViewReloader {
  constructor(private readonly views: Reloadable[]) {}

  reload(): void {
    for (const view of this.views) void view.reload();
  }
}
