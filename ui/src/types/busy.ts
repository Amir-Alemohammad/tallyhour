/** What a `BusyGuard` run reports: it did not start, or it ran (`value` is `null` after a failure). */
export type Guarded<T> = { skipped: true } | { skipped: false; value: T | null };
