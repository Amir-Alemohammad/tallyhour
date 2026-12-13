import type { Loadable } from "../types/projects";

/** Brings the UI in line after the timer changed behind its back (tray, idle prompt, midnight). */
export class TimerSync {
  constructor(
    private readonly tracker: Loadable,
    private readonly views: { reload(): void },
  ) {}

  async refresh(): Promise<void> {
    await this.tracker.load();
    this.views.reload();
  }
}
