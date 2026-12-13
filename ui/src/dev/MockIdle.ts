import { IDLE_PREVIEW_MINUTES } from "../constants/idle";
import { MOCK_IDLE_STALE } from "../constants/mock";
import { MS_PER_MINUTE } from "../constants/time";
import { IdleSample } from "../services/IdleSample";
import type { EntryView } from "../types/generated/EntryView";
import type { IdleChoice } from "../types/generated/IdleChoice";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import type { MockIdlePeriod } from "../types/mock";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import type { MockTimer } from "./MockTimer";
import type { MockViews } from "./MockViews";

/**
 * The idle prompt and its answers for the dev mock: a sanctioned Rust-authoritative duplicate
 * (ruling F12) of `IdleService`, kept to the same rules (R7 trim, R9 stale, row 8 discard).
 */
export class MockIdle {
  private pending: MockIdlePeriod | null = null;

  constructor(
    private readonly db: MockDb,
    private readonly views: MockViews,
    private readonly timer: MockTimer,
    private readonly now: () => number,
  ) {}

  /** Remembers a 12 minute away period on the running entry and returns its prompt. */
  sample(): IdlePromptView | null {
    const running = this.timer.running();
    this.pending = null;
    if (running === null) return null;
    const back = this.now();
    this.pending = {
      entryId: running.id,
      entryStartMs: running.start_utc_ms,
      sinceMs: back - IDLE_PREVIEW_MINUTES * MS_PER_MINUTE,
      backMs: back,
    };
    return IdleSample.preview(back, running);
  }

  /** Applies `choice` to the pending period and always clears it. */
  resolve(choice: IdleChoice): EntryView | null {
    const period = this.current();
    this.pending = null;
    if (choice === "keep") return this.timer.running();
    if (choice === "trim") return this.trim(period);
    return this.stop(period);
  }

  /** The pending period cut to its entry's start; stale when the timer is another entry. */
  private current(): MockIdlePeriod {
    const running = this.db.running();
    const period = this.pending;
    const about =
      period !== null &&
      running !== null &&
      period.entryId === running.id &&
      period.entryStartMs === running.start_utc_ms &&
      period.backMs > running.start_utc_ms;
    if (!about) throw MockError.invalid(MOCK_IDLE_STALE);
    return { ...period, sinceMs: Math.max(period.sinceMs, running.start_utc_ms) };
  }

  /** Moves the start forward by the time away, never past now and never back. */
  private trim(period: MockIdlePeriod): EntryView | null {
    const length = Math.max(period.backMs - period.sinceMs, 0);
    const start = Math.max(period.entryStartMs, Math.min(period.entryStartMs + length, this.now()));
    this.timer.moveStart(start);
    return this.timer.running();
  }

  /** Ends the entry at `since`, or discards it when no whole minute was worked. */
  private stop(period: MockIdlePeriod): EntryView | null {
    if (this.minutesOf(period.sinceMs - period.entryStartMs) <= 0) {
      this.timer.discard();
      return null;
    }
    return this.views.optional(this.timer.stopAt(period.sinceMs));
  }

  /** Whole minutes, half up, like `DurationFormat::minutes_of`. */
  private minutesOf(ms: number): number {
    return Math.floor((ms + MS_PER_MINUTE / 2) / MS_PER_MINUTE);
  }
}
