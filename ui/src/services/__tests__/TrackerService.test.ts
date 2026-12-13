import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import type { EntryFields } from "../../types/generated/EntryFields";
import type { SpanInput } from "../../types/generated/SpanInput";
import { TrackerService } from "../TrackerService";

const FIELDS: EntryFields = {
  description: "Report",
  project_id: 3,
  tag_ids: [1, 2],
  billable: true,
};
const SPAN: SpanInput = { date: "2026-12-13", from: "09:00", to: "10:30" };

let calls: Array<[string, unknown]>;

beforeEach(() => {
  calls = [];
  mockIPC((cmd, args) => {
    calls.push([cmd, args]);
    return null;
  });
});
afterEach(() => clearMocks());

describe("TrackerService", () => {
  it("sends snake_case argument keys", async () => {
    await new TrackerService().updateEntry(7, FIELDS, null);
    await new TrackerService().restoreEntry(FIELDS, 1000, 61000);
    expect(calls).toEqual([
      ["update_entry", { id: 7, fields: FIELDS, span: null }],
      ["restore_entry", { fields: FIELDS, start_utc_ms: 1000, end_utc_ms: 61000 }],
    ]);
  });

  it("maps every tracker method to its command", async () => {
    const t = new TrackerService();
    await t.getRunning();
    await t.startTimer(FIELDS);
    await t.stopTimer();
    await t.discardTimer();
    await t.updateRunning(FIELDS);
    await t.continueEntry(5);
    await t.createEntry(FIELDS, SPAN);
    await t.updateEntry(7, FIELDS, SPAN);
    await t.deleteEntry(9);
    await t.listRecent(28);
    await t.weekTotal();
    expect(calls).toEqual([
      ["get_running", {}],
      ["start_timer", { fields: FIELDS }],
      ["stop_timer", {}],
      ["discard_timer", {}],
      ["update_running", { fields: FIELDS }],
      ["continue_entry", { id: 5 }],
      ["create_entry", { fields: FIELDS, span: SPAN }],
      ["update_entry", { id: 7, fields: FIELDS, span: SPAN }],
      ["delete_entry", { id: 9 }],
      ["list_recent", { days: 28 }],
      ["week_total", {}],
    ]);
  });
});
