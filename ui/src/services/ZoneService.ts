import { COMMANDS } from "../constants/commands";
import type { ZoneOption } from "../types/generated/ZoneOption";
import type { ZoneView } from "../types/generated/ZoneView";
import type { ZoneApi } from "../types/zone";
import { TauriBridge } from "./TauriBridge";

export class ZoneService implements ZoneApi {
  getTimeZone(): Promise<ZoneView> {
    return TauriBridge.invoke(COMMANDS.getTimeZone);
  }
  listTimeZones(): Promise<ZoneOption[]> {
    return TauriBridge.invoke(COMMANDS.listTimeZones);
  }
  setTimeZone(choice: string | null): Promise<ZoneView> {
    return TauriBridge.invoke(COMMANDS.setTimeZone, { choice });
  }
}
