import { MOCK_SYSTEM_ZONE, MOCK_ZONES } from "../constants/mock";
import type { ZoneOption } from "../types/generated/ZoneOption";
import type { ZoneView } from "../types/generated/ZoneView";
import { MockError } from "./MockError";

/** The time zone commands: a sanctioned duplicate (ruling F12) of Rust's zone service. */
export class MockZone {
  private choice: string | null = null;

  view(): ZoneView {
    const name = this.choice ?? MOCK_SYSTEM_ZONE;
    return {
      choice: this.choice,
      name,
      label: MockZone.label(name),
      is_system: this.choice === null,
    };
  }

  options(): ZoneOption[] {
    const system = { name: MOCK_SYSTEM_ZONE, label: `System (${MOCK_SYSTEM_ZONE})` };
    return [system, ...MOCK_ZONES.map((name) => ({ name, label: MockZone.label(name) }))];
  }

  set(choice: string | null): ZoneView {
    if (choice !== null && !MOCK_ZONES.includes(choice)) {
      throw MockError.invalid(`Unknown time zone “${choice}”`);
    }
    this.choice = choice;
    return this.view();
  }

  private static label(name: string): string {
    return `${name} (${MockZone.offset(name)})`;
  }

  private static offset(name: string): string {
    const parts = new Intl.DateTimeFormat("en-US", { timeZone: name, timeZoneName: "longOffset" });
    const zone = parts.formatToParts(Date.now()).find((part) => part.type === "timeZoneName");
    return (zone?.value ?? "GMT").replace("GMT", "UTC") || "UTC";
  }
}
