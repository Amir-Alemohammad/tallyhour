import { ZONE_PARTS_LOCALE } from "../constants/zone";
import type { ZoneParts } from "../types/zone";
import { DateText } from "./DateText";
import { TimeText } from "./TimeText";

/** Reads "now" as a wall-clock date and time in one IANA zone, whatever the browser's zone is. */
export class ZoneClock {
  private readonly parts: Intl.DateTimeFormat;

  constructor(zone: string) {
    this.parts = new Intl.DateTimeFormat(ZONE_PARTS_LOCALE, {
      timeZone: zone,
      hourCycle: "h23",
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  /** A clock in the browser's own zone, the one the webview shows times in. */
  static browser(): ZoneClock {
    return new ZoneClock(Intl.DateTimeFormat().resolvedOptions().timeZone);
  }

  /** The zone's calendar date as a local-midnight `Date`, so `DateText` arithmetic still works. */
  today(ms: number = Date.now()): Date {
    const { year, month, day } = this.partsOf(ms);
    return new Date(year, month - 1, day);
  }

  isoDate(ms: number): string {
    return DateText.iso(this.today(ms));
  }

  /** `HH:MM`, 24 hours. */
  clock(ms: number): string {
    const { hour, minute } = this.partsOf(ms);
    return TimeText.format(hour, minute);
  }

  /** 0 = Sunday. */
  weekday(ms: number): number {
    return this.today(ms).getDay();
  }

  private partsOf(ms: number): ZoneParts {
    const found: Record<string, number> = {};
    for (const part of this.parts.formatToParts(ms)) found[part.type] = Number(part.value);
    return {
      year: found.year,
      month: found.month,
      day: found.day,
      hour: found.hour,
      minute: found.minute,
    };
  }
}
