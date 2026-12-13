import { COMMANDS } from "../constants/commands";
import type { AppControlApi } from "../types/api";
import { TauriBridge } from "./TauriBridge";

export class AppControlService implements AppControlApi {
  quit(): Promise<void> {
    return TauriBridge.invoke(COMMANDS.quitApp);
  }
}
