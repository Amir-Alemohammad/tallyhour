import { MS_PER_MINUTE } from "../constants/time";
import type { CalendarBlockView } from "../types/generated/CalendarBlockView";
import type { CalendarDayView } from "../types/generated/CalendarDayView";
import { DurationText } from "./DurationText";
import { LiveMinutes } from "./LiveMinutes";

/** Ticks the running block between reloads; Rust stays the authority for stored figures. */
export class CalendarLive {
  /** Height in minutes: the running block grows from its visible part, capped at the window end. */
  static height(block: CalendarBlockView, asOfMs: number, nowMs: number): number {
    if (block.live === null) return block.height;
    const elapsed = Math.max(0, nowMs - asOfMs) / MS_PER_MINUTE;
    const grown = Math.min(block.live.limit_minutes, block.live.visible_minutes + elapsed);
    return Math.max(block.height, grown);
  }

  /** The day's total text, with the running entry's minutes added on the day it runs. */
  static dayTotal(day: CalendarDayView, nowMs: number): string {
    const running = day.blocks.find((block) => block.live !== null);
    if (running === undefined) return day.total_label;
    return DurationText.hm(
      day.finished_minutes + LiveMinutes.since(running.entry.start_utc_ms, nowMs),
    );
  }
}
