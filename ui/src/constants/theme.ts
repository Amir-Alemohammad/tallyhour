import type { ResolvedTheme } from "../types/theme";

export const THEME_ATTRIBUTE = "data-theme";
export const TOGGLE_LABEL: Record<ResolvedTheme, string> = {
  dark: "Light theme",
  light: "Dark theme",
};
export const DARK_QUERY = "(prefers-color-scheme: dark)";
