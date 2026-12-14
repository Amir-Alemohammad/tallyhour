/** Builds the instants tests feed to clocks. */
export class Instants {
  /** Epoch ms of an ISO string; one without a zone suffix reads as browser-local time. */
  static at(iso: string): number {
    return new Date(iso).getTime();
  }

  /** Epoch ms of a browser-local time on the given day of December 2026. */
  static december(day: number, hour: number, minute = 0): number {
    return new Date(2026, 11, day, hour, minute, 0).getTime();
  }
}
