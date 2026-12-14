import type { ZoneOption } from "../types/generated/ZoneOption";
import type { ZoneView } from "../types/generated/ZoneView";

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

  /** The system zone as the backend reports it before any choice is made. */
  static systemView(): ZoneView {
    return {
      choice: null,
      name: "Europe/Madrid",
      label: "Europe/Madrid (UTC+01:00)",
      is_system: true,
    };
  }
}
