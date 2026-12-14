import type { ZoneOption } from "../types/generated/ZoneOption";

/** The zone choices the card tests pick from; System comes first, like the backend list. */
export class ZoneFixture {
  static options(): ZoneOption[] {
    return [
      { name: "Europe/Madrid", label: "System (Europe/Madrid)" },
      { name: "Asia/Tehran", label: "Asia/Tehran (UTC+03:30)" },
      { name: "UTC", label: "UTC (UTC+00:00)" },
      { name: "America/Los_Angeles", label: "America/Los_Angeles (UTC-08:00)" },
    ];
  }
}
