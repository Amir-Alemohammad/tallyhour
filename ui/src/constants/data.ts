import type { OrderOption } from "../types/data";

export const ORDER_OPTIONS: OrderOption[] = [
  { value: "day_first", label: "Day first (31/12)" },
  { value: "month_first", label: "Month first (12/31)" },
];

export const DATA_TEXT = {
  importTitle: "Import from Clockify",
  orderQuestion: "Which order are the dates in?",
  orderSampleBefore: "The first date in the file is ",
  orderSampleAfter: ".",
  orderWaiting: "Pick the date order to see what will be imported.",
  newProjects: "New projects",
  newTags: "New tags",
  skippedRows: "Skipped rows",
  moreBefore: "… and ",
  moreAfter: " more",
  cancel: "Cancel",
  restoreTitle: "Restore from backup",
  replaceAll: "Replace all data",
} as const;
