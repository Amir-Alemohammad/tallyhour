import { AppClock } from "../services/AppClock";
import { ZoneClock } from "../services/ZoneClock";

/** Lets a test pick the app clock's zone and puts the previous clock back afterwards. */
export class ClockScope {
  private saved: ZoneClock | null = null;

  /** Remembers the current clock; with a zone, also switches to it. */
  enter(zone?: string): void {
    this.saved ??= AppClock.current();
    if (zone) AppClock.use(new ZoneClock(zone));
  }

  leave(): void {
    if (this.saved) AppClock.use(this.saved);
    this.saved = null;
  }
}
