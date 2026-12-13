import { IDLE_PREVIEW_MINUTES } from "../constants/idle";
import { MOCK_IDLE_STALE } from "../constants/mock";
import { MS_PER_MINUTE } from "../constants/time";
import { IdleSample } from "../services/IdleSample";
import type { EntryView } from "../types/generated/EntryView";
import type { IdleChoice } from "../types/generated/IdleChoice";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import type { MockIdlePeriod, MockIdleWaiting } from "../types/mock";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import type { MockTimer } from "./MockTimer";
import type { MockViews } from "./MockViews";

/**
 * The idle prompt and its answers for the dev mock: a sanctioned Rust-authoritative duplicate
 * (ruling F12) of `IdleInbox`, `IdleAnswer` and `IdleService`, kept to the same rules (one
 * numbered prompt at a time, R7 trim, R9 stale, row 8 discard).
 */
export class MockIdle {
  private waiting: MockIdleWaiting | null = null;
  private nextId = 1;

  constructor(
    private readonly db: MockDb,
    private readonly views: MockViews,
    private readonly timer: MockTimer,
    private readonly now: () => number,
  ) {}

  /**
   * Holds a 12 minute away period on the running entry and returns its prompt; `null` with no
   * timer or while a prompt about the running entry still waits. One about another entry is
   * dropped first, as the tracking loop does.
   */
  sample(): IdlePromptView | null {
    const running = this.timer.running();
    this.expireUnless(running);
    if (running === null || this.waiting !== null) return null;
    const back = this.now();
    const prompt = { ...IdleSample.preview(back, running), prompt_id: this.nextId++ };
    this.waiting = {
      period: {
        entryId: running.id,
        entryStartMs: running.start_utc_ms,
        sinceMs: back - IDLE_PREVIEW_MINUTES * MS_PER_MINUTE,
        backMs: back,
      },
      prompt,
    };
    return prompt;
  }

  /** The waiting prompt; one about an entry that no longer runs is dropped first. */
  pending(): IdlePromptView | null {
    this.expireUnless(this.timer.running());
    return this.waiting?.prompt ?? null;
  }

  /** Drops a waiting prompt not about `running`, like `IdleInbox::expire_unless`. */
  private expireUnless(running: EntryView | null): void {
    if (this.waiting !== null && !this.isAbout(this.waiting.period, running)) this.waiting = null;
  }

  /**
   * Applies `choice` to prompt `promptId`. It leaves the inbox once settled (carried out, or
   * stale); an answer to another prompt is stale and keeps the waiting one.
   */
  resolve(promptId: number, choice: IdleChoice): EntryView | null {
    const waiting = this.waiting?.prompt.prompt_id === promptId ? this.waiting : null;
    let period: MockIdlePeriod;
    try {
      period = this.current(waiting?.period ?? null);
    } catch (stale) {
      this.takeIf(promptId);
      throw stale;
    }
    const entry = this.apply(period, choice);
    this.takeIf(promptId);
    return entry;
  }

  private apply(period: MockIdlePeriod, choice: IdleChoice): EntryView | null {
    if (choice === "keep") return this.timer.running();
    if (choice === "trim") return this.trim(period);
    return this.stop(period);
  }

  private takeIf(promptId: number): void {
    if (this.waiting?.prompt.prompt_id === promptId) this.waiting = null;
  }

  /** The same entry by id and start (ids are reused after a discard). */
  private isAbout(
    period: MockIdlePeriod,
    running: Pick<EntryView, "id" | "start_utc_ms"> | null,
  ): boolean {
    return (
      running !== null &&
      period.entryId === running.id &&
      period.entryStartMs === running.start_utc_ms
    );
  }

  /** The period cut to its entry's start; stale when missing or the timer is another entry. */
  private current(period: MockIdlePeriod | null): MockIdlePeriod {
    const running = this.db.running();
    const about =
      period !== null &&
      running !== null &&
      this.isAbout(period, running) &&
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
