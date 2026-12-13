import { BLOCK_GAP_PX, BLOCK_INSET_PX, PX_PER_HOUR } from "../constants/calendar";
import { MINUTES_PER_HOUR } from "../constants/time";
import type { CalendarBlockView } from "../types/generated/CalendarBlockView";

const PERCENT = 100;

/** Converts Rust's minute placement into pixels; it never decides where a block goes. */
export class CalendarLayout {
  static px(minutes: number): number {
    return (minutes * PX_PER_HOUR) / MINUTES_PER_HOUR;
  }

  static gridHeight(windowMinutes: number): number {
    return CalendarLayout.px(windowMinutes);
  }

  static blockStyle(block: CalendarBlockView, heightMinutes: number): string {
    const width = PERCENT / block.columns;
    const left = width * block.column;
    const height = CalendarLayout.px(heightMinutes) - BLOCK_GAP_PX;
    return (
      `top: ${CalendarLayout.px(block.top)}px; height: ${height}px; ` +
      `left: calc(${left}% + ${BLOCK_INSET_PX}px); width: calc(${width}% - ${2 * BLOCK_INSET_PX}px)`
    );
  }
}
