/** Locale used only to get numeric date parts from `Intl`; it never reaches the screen. */
export const ZONE_PARTS_LOCALE = "en-CA";

export const ZONE_TEXT = {
  title: "Time zone",
  searchLabel: "Search time zones",
  searchPlaceholder: "Search…",
  empty: "No matches",
  warning:
    "Existing entries will be shown in the new zone. Entries near midnight may move to another day, which can change monthly totals.",
  timesInBefore: "Times in ",
  importBefore: "Clock times are read in ",
  importAfter: ".",
};

/** The ` (UTC±HH:MM)` tail that a zone label adds to the zone name. */
export const ZONE_OFFSET_SUFFIX = / \(UTC[+-]\d{2}:\d{2}\)$/;
