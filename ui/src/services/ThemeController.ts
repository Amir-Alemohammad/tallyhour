import { THEME_ATTRIBUTE } from "../constants/theme";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import type { ResolvedTheme } from "../types/theme";

export class ThemeController {
  static resolve(choice: ThemeChoice, systemDark: boolean): ResolvedTheme {
    if (choice === "system") return systemDark ? "dark" : "light";
    return choice;
  }

  static apply(root: HTMLElement, theme: ResolvedTheme): void {
    root.setAttribute(THEME_ATTRIBUTE, theme);
  }
}
