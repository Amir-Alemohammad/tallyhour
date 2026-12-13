import { MS_PER_MINUTE } from "../constants/time";

/** Whole minutes a running entry has lasted, rounded half up like Rust's per-entry rounding. */
export class LiveMinutes {
  static since(startMs: number, nowMs: number): number {
    return Math.round(Math.max(0, nowMs - startMs) / MS_PER_MINUTE);
  }
}
