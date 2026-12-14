import { ZoneClock } from "./ZoneClock";

/** The one clock the whole UI reads "now" and "today" from; `ZoneStore` swaps its zone. */
export class AppClock {
  private static clock = ZoneClock.browser();

  static current(): ZoneClock {
    return AppClock.clock;
  }

  static use(clock: ZoneClock): void {
    AppClock.clock = clock;
  }
}
