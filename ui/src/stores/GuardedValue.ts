import type { Guarded } from "../types/busy";

/** Reads a `Guarded` result. */
export class GuardedValue {
  /** The action's value, or `null` when it was skipped or failed. */
  static of<T>(result: Guarded<T>): T | null {
    return result.skipped ? null : result.value;
  }
}
