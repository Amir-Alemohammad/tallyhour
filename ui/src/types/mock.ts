import type { EntryFields } from "./generated/EntryFields";
import type { ProjectView } from "./generated/ProjectView";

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
  /** The estimate in whole hours; absent means none. */
  estimateHours?: number;
};

/** A stored project in the dev-only `MockBackend`: the view plus its estimate. */
export type MockProject = ProjectView & { estimate_minutes: number | null };

/** An exact ratio of two integers, so the mock pay never uses floating point. */
export type MockFraction = { num: bigint; den: bigint };

/** A typed amount split into digits: no floating point ever touches it. */
export type MockAmountValue = { negative: boolean; integer: string; fraction: string };

/** How one currency is written: text around the number and the decimals it keeps. */
export type MockCurrencyFormat = { prefix: string; suffix: string; decimals: number };
