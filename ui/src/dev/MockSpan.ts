import { MOCK_INVALID_SPAN } from "../constants/mock";
import { MS_PER_MINUTE } from "../constants/time";
import { DateText } from "../services/DateText";
import { LiveSeconds } from "../services/LiveSeconds";
import { TimeText } from "../services/TimeText";
import type { SpanInput } from "../types/generated/SpanInput";
import { MockError } from "./MockError";

/** Turns a local date and times into UTC milliseconds, like the Rust `LocalSpan` (no DST checks). */
export class MockSpan {
  static resolve(span: SpanInput): [number, number] {
    const day = DateText.parse(span.date);
    const minutes = TimeText.spanMinutes(span.from, span.to);
    if (day === null || minutes === null || minutes === 0)
      throw MockError.invalid(MOCK_INVALID_SPAN);
    const [hours, mins] = span.from.split(":").map(Number);
    const start = new Date(day.getFullYear(), day.getMonth(), day.getDate(), hours, mins).getTime();
    return [start, start + minutes * MS_PER_MINUTE];
  }

  /** Whole seconds, floored, like the Rust `TimeEntry::seconds`. */
  static seconds(startMs: number, endMs: number): number {
    return LiveSeconds.since(startMs, endMs);
  }

  static minutes(startMs: number, endMs: number): number {
    return Math.round((endMs - startMs) / MS_PER_MINUTE);
  }
}
