export type EntryMode = "timer" | "manual";

export type EntryFormState = {
  description: string;
  projectId: number | null;
  tagIds: number[];
  billable: boolean;
  date: string;
  from: string;
  to: string;
};
