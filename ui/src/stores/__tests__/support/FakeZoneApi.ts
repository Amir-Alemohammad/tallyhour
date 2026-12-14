import { vi } from "vitest";
import type { ZoneApi } from "../../../types/zone";
import type { ZoneView } from "../../../types/generated/ZoneView";

export class FakeZoneApi implements ZoneApi {
  getTimeZone = vi
    .fn<ZoneApi["getTimeZone"]>()
    .mockResolvedValue(FakeZoneApi.view("Europe/Madrid"));
  listTimeZones = vi.fn<ZoneApi["listTimeZones"]>().mockResolvedValue([]);
  setTimeZone = vi
    .fn<ZoneApi["setTimeZone"]>()
    .mockImplementation(async (choice) => FakeZoneApi.view(choice ?? "Europe/Madrid", choice));

  static view(name: string, choice: string | null = null): ZoneView {
    return { choice, name, label: `${name} (UTC)`, is_system: choice === null };
  }
}
