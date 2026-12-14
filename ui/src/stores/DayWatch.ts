import type { Readable } from "svelte/store";
import { AppClock } from "../services/AppClock";

/** Refreshes the timer views once each time the work-zone date rolls over (a running timer, "Today"). */
export class DayWatch {
  constructor(
    private readonly ticker: { now: Readable<number> },
    private readonly timer: { refresh(): Promise<void> },
  ) {}

  /** Starts watching the clock; the returned function stops it. */
  start(): () => void {
    let day: string | null = null;
    return this.ticker.now.subscribe((ms) => {
      const today = AppClock.current().isoDate(ms);
      const rolledOver = day !== null && day !== today;
      day = today;
      if (rolledOver) void this.timer.refresh();
    });
  }
}
