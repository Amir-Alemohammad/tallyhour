import type { ZoneOption } from "./generated/ZoneOption";
import type { ZoneView } from "./generated/ZoneView";

export interface ZoneApi {
  getTimeZone(): Promise<ZoneView>;
  listTimeZones(): Promise<ZoneOption[]>;
  setTimeZone(choice: string | null): Promise<ZoneView>;
}

/** The numeric calendar and clock fields of one instant in a zone. */
export interface ZoneParts {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
}
