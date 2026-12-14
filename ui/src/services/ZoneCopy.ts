import { ZONE_OFFSET_SUFFIX, ZONE_TEXT } from "../constants/zone";

/** The zone texts that carry a zone name. */
export class ZoneCopy {
  static timesIn(name: string): string {
    return `${ZONE_TEXT.timesInBefore}${name}`;
  }

  /** `zoneLabel` is `<name> (UTC±HH:MM)`; the line names the zone only. */
  static importLine(zoneLabel: string): string {
    const name = zoneLabel.replace(ZONE_OFFSET_SUFFIX, "");
    return `${ZONE_TEXT.importBefore}${name}${ZONE_TEXT.importAfter}`;
  }
}
