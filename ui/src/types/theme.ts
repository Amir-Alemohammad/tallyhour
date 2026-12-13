export type ResolvedTheme = "dark" | "light";

export type SystemMedia = Pick<
  MediaQueryList,
  "matches" | "addEventListener" | "removeEventListener"
>;
