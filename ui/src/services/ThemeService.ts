import { COMMANDS } from "../constants/commands";
import type { ThemeApi } from "../types/api";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import { TauriBridge } from "./TauriBridge";

export class ThemeService implements ThemeApi {
  getTheme(): Promise<ThemeChoice> {
    return TauriBridge.invoke(COMMANDS.getTheme);
  }
  setTheme(theme: ThemeChoice): Promise<ThemeChoice> {
    return TauriBridge.invoke(COMMANDS.setTheme, { theme });
  }
}
