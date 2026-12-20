import { MS_PER_SECOND } from "../constants/time";

/** Whole seconds a running entry has lasted, floored like Rust's per-entry seconds. */
export class LiveSeconds {
  static since(startMs: number, nowMs: number): number {
    return Math.floor(Math.max(0, nowMs - startMs) / MS_PER_SECOND);
  }
}
