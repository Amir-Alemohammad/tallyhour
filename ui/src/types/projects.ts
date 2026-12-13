export type ProjectDraftState = {
  id: number | null;
  name: string;
  color: string;
  billable_default: boolean;
  estimate: string;
};

export type ProjectsTab = "projects" | "tags";

/** How a project save ended: `inline` is for the dialog to show, `failed` was already toasted. */
export type ProjectSaveOutcome =
  { kind: "saved" } | { kind: "inline"; message: string } | { kind: "failed" };

/** What `CatalogSync` reloads: anything with an async `load`. */
export interface Loadable {
  load(): Promise<void>;
}
