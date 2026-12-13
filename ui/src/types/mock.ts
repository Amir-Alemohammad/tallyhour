import type { EntryFields } from "./generated/EntryFields";

/** A stored entry in the dev-only `MockBackend`; `end_utc_ms` is `null` while running. */
export type MockEntry = EntryFields & {
  id: number;
  start_utc_ms: number;
  end_utc_ms: number | null;
};

/** One seeded project and the descriptions and tag its seeded entries use. */
export type MockSeedProject = {
  name: string;
  color: string;
  billable: boolean;
  tag: string;
  descriptions: string[];
};
