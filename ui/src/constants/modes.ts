import type { IconName } from "./icons";
import type { EntryMode } from "../types/tracker";

export const ENTRY_MODES: { value: EntryMode; label: string; icon: IconName }[] = [
  { value: "timer", label: "Timer mode", icon: "clock" },
  { value: "manual", label: "Manual entry mode", icon: "list" },
];
