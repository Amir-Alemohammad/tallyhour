import type { EntryFields } from "./generated/EntryFields";
import type { IdlePromptView } from "./generated/IdlePromptView";
import type { ProjectView } from "./generated/ProjectView";

/** A local date range, both ends inclusive, at local midnight. */
export type MockPeriod = { start: Date; end: Date };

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

/** One finished entry resolved for a report: local date, rounded minutes and display names. */
export type MockReportRow = {
  entry: MockEntry;
  date: Date;
  minutes: number;
  description: string;
  project_id: number | null;
  project_name: string;
  project_color: string;
  tag_names: string[];
  billable: boolean;
};

/** A summed report line before it is formatted. */
export type MockGroup = {
  key: string;
  name: string;
  color: string | null;
  subtitle: string | null;
  minutes: number;
  entryCount: number;
};

/** The exact pay figures of one period; money is in ten-thousandths like `MockAmount.units`. */
export type MockSettlement = {
  required: MockFraction;
  difference: MockFraction;
  overtime: MockFraction;
  /** Pay per worked minute. */
  minuteRate: MockFraction;
  hourlyRate: MockFraction;
  regular: MockFraction;
  overtimePay: MockFraction;
  total: MockFraction;
};

/** A money amount split around its number, like the Rust `MoneyKpi`. */
export type MockMoneyParts = { prefix: string; amount: string; suffix: string };

/** One chart bucket before it is drawn: a day or a month with its target. */
export type MockBucket = { label: string; minutes: number; target: MockFraction; weekend: boolean };

/** `emptyEntries` starts without any seeded entry, the running one included. */
export type MockBackendOptions = { emptyEntries?: boolean };

/** Where an entry sits in a calendar day window, in minutes from the window start. */
export type MockBlockSpan = {
  top: number;
  height: number;
  visible: number;
  cut_top: boolean;
  cut_bottom: boolean;
};

/** The side-by-side slot of one calendar block. */
export type MockColumnSlot = { column: number; columns: number };

/** The away period `MockIdle` remembers between the prompt and the answer. */
export type MockIdlePeriod = {
  entryId: number;
  entryStartMs: number;
  sinceMs: number;
  backMs: number;
};

/** The mock inbox's one waiting prompt and its period. */
export type MockIdleWaiting = { period: MockIdlePeriod; prompt: IdlePromptView };

/** Handles the browser visual check calls from the console or a script (dev mode `mock`). */
export type MockHooks = { idle: () => void; tray: () => void };

declare global {
  interface Window {
    tallyhourMock?: MockHooks;
  }
}

/** One row of the fixed sample the mock imports in place of a Clockify file. */
export type MockSampleRow = { description: string; start: number; end: number };
