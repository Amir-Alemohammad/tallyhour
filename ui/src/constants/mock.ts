import type { MockSeedProject } from "../types/mock";

/** Seed of the mockup's `seed()`, used by the dev-only `MockBackend`. */
export const MOCK_SEED_PROJECTS: MockSeedProject[] = [
  {
    name: "Platform API",
    color: "#4C8DFF",
    billable: true,
    tag: "backend",
    descriptions: [
      "Rate limiter for public API",
      "Payment webhook retries",
      "Pagination for /v2/orders",
      "Webhook signature checks",
      "Fix flaky auth test",
    ],
  },
  {
    name: "Dashboard UI",
    color: "#F28C38",
    billable: true,
    tag: "frontend",
    descriptions: [
      "Report filters panel",
      "Chart tooltip polish",
      "Filter chips component",
      "Dark theme fixes",
    ],
  },
  {
    name: "Billing migration",
    color: "#A77BF3",
    billable: true,
    tag: "backend",
    descriptions: ["Invoice export job", "Data model for refunds", "Move old invoices"],
  },
  {
    name: "Meetings",
    color: "#8A949B",
    billable: true,
    tag: "team",
    descriptions: ["Standup + planning", "Sprint review", "1:1 with manager", "Weekly sync"],
  },
  {
    name: "Research",
    color: "#2BB3A3",
    billable: false,
    tag: "reading",
    descriptions: ["Read papers on CRDT sync", "Benchmark notes", "SQLite WAL tuning"],
  },
];

export const MOCK_SEED_TAGS = ["backend", "frontend", "team", "reading", "bugfix"];
export const MOCK_SEED_DAYS = 20;
export const MOCK_RANDOM_SEED = 20261213;
/** Cumulative odds of picking each seed project, in `MOCK_SEED_PROJECTS` order. */
export const MOCK_PROJECT_ODDS = [0.4, 0.66, 0.86, 0.94, 1];
export const MOCK_MEETINGS_INDEX = 3;

export const MOCK_RUNNING = {
  description: "Export spec for salary report",
  projectIndex: 0,
  tag: "backend",
  minutesAgo: 84,
};

/** Mirrors of the Rust constants the mock must match. */
export const MOCK_TODAY_PREFIX = "Today · ";
export const MOCK_RANGE_SEPARATOR = " – ";
export const MOCK_MAX_RECENT_DAYS = 3660;
export const MOCK_PROJECT_PALETTE = [
  "#4C8DFF",
  "#F28C38",
  "#A77BF3",
  "#2BB3A3",
  "#E5484D",
  "#E6B422",
  "#3DD68C",
  "#8A949B",
];
export const MOCK_NO_PROJECT_COLOR = "#8A949B";
export const MOCK_ERROR_CODES = {
  notFound: "not_found",
  invalidInput: "invalid_input",
  duplicateName: "duplicate_name",
} as const;
export const MOCK_INVALID_SPAN = "Check the date and times";
export const MOCK_EMPTY_PROJECT_NAME = "Give the project a name";
export const MOCK_EMPTY_TAG_NAME = "Give the tag a name";
export const MOCK_RUNNING_ENTRY_SPAN = "Stop the timer before changing its times";
/** Shape of a seeded workday, from the mockup's `seed()`. */
export const MOCK_DAY = {
  firstStartMinute: 9 * 60,
  startStepMinutes: 10,
  startSteps: 3,
  baseEntries: 3,
  extraEntryOdds: 0.5,
  meetingFirstOdds: 0.5,
  meetingBaseMinutes: 30,
  meetingStepMinutes: 15,
  meetingSteps: 4,
  workBaseMinutes: 95,
  workStepMinutes: 5,
  workSteps: 22,
  lunchAfterIndex: 1,
  lunchMinutes: 45,
  gapBaseMinutes: 5,
  gapStepMinutes: 5,
  gapSteps: 4,
} as const;
