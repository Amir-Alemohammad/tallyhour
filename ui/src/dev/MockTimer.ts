import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { MockEntry } from "../types/mock";
import { MockDb } from "./MockDb";
import type { MockViews } from "./MockViews";

/** The timer commands (`get_running`, `start_timer`, …) over the mock tables. */
export class MockTimer {
  constructor(
    private readonly db: MockDb,
    private readonly views: MockViews,
    private readonly now: () => number,
  ) {}

  running(): EntryView | null {
    return this.views.optional(this.db.running());
  }

  /** Stops any running entry first. */
  start(fields: EntryFields): EntryView {
    const now = this.now();
    this.stopAt(now);
    return this.views.entry(this.db.insert(fields, now, null));
  }

  stop(): EntryView | null {
    return this.views.optional(this.stopAt(this.now()));
  }

  discard(): boolean {
    const running = this.db.running();
    if (running) this.db.remove(running.id);
    return running !== null;
  }

  updateRunning(fields: EntryFields): EntryView | null {
    const running = this.db.running();
    if (!running) return null;
    return this.views.entry(this.db.update(running, fields, running.start_utc_ms, null));
  }

  continueEntry(id: number): EntryView {
    return this.start(MockDb.fieldsOf(this.db.get(id)));
  }

  /** Ends the running entry at `endMs`, never before its start. */
  stopAt(endMs: number): MockEntry | null {
    const running = this.db.running();
    if (running) running.end_utc_ms = Math.max(endMs, running.start_utc_ms);
    return running;
  }

  /** Moves the running entry's start to `startMs`; it stays open. */
  moveStart(startMs: number): MockEntry | null {
    const running = this.db.running();
    if (running) running.start_utc_ms = startMs;
    return running;
  }
}
