/** Calendar texts that depend on values; the fixed ones live in `CALENDAR_TEXT`. */
export class CalendarCopy {
  static slotAria(day: string, from: string): string {
    return `Add time on ${day} at ${from}`;
  }
}
