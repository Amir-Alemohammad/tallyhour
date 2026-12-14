import { ZONE_TEXT } from "../constants/zone";

/** The zone texts that carry a zone name. */
export class ZoneCopy {
  static timesIn(name: string): string {
    return `${ZONE_TEXT.timesInBefore}${name}`;
  }

  static importLine(name: string): string {
    return `${ZONE_TEXT.importBefore}${name}${ZONE_TEXT.importAfter}`;
  }
}
