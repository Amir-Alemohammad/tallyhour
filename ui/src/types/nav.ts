import type { IconName } from "../constants/icons";

export type Screen = "tracker" | "calendar" | "reports" | "projects" | "settings";

export type NavItem = { screen: Screen; label: string; icon: IconName };
