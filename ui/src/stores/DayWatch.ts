import type { Readable } from "svelte/store";
import { DateText } from "../services/DateText";

/** Refreshes the timer views once each time the local date rolls over (a running timer, "Today"). */
export class DayWatch {
  constructor(
    private readonly ticker: { now: Readable<number> },
    private readonly timer: { refresh(): Promise<void> },
  ) {}

  /** Starts watching the clock; the returned function stops it. */
  start(): () => void {
    let day: string | null = null;
    return this.ticker.now.subscribe((ms) => {
      const today = DateText.iso(new Date(ms));
      const rolledOver = day !== null && day !== today;
      day = today;
      if (rolledOver) void this.timer.refresh();
    });
  }
}
