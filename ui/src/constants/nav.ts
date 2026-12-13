import type { NavItem } from "../types/nav";

export const NAV_ITEMS: readonly NavItem[] = [
  { screen: "tracker", label: "Time tracker", icon: "clock" },
  { screen: "calendar", label: "Calendar", icon: "calendar" },
  { screen: "reports", label: "Reports", icon: "reports" },
  { screen: "projects", label: "Projects", icon: "projects" },
  { screen: "settings", label: "Settings", icon: "settings" },
];

export const PLACEHOLDER_TEXT = "Coming in a later version.";
