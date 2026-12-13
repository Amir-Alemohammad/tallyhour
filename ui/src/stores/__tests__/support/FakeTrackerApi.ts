import { vi } from "vitest";
import type { TrackerApi } from "../../../types/api";
import type { EntryView } from "../../../types/generated/EntryView";

export class FakeTrackerApi implements TrackerApi {
  getRunning = vi.fn<TrackerApi["getRunning"]>().mockResolvedValue(null);
  startTimer = vi
    .fn<TrackerApi["startTimer"]>()
    .mockImplementation(async (fields) => FakeTrackerApi.view({ ...fields, end_utc_ms: null }));
  stopTimer = vi.fn<TrackerApi["stopTimer"]>().mockResolvedValue(FakeTrackerApi.view());
  discardTimer = vi.fn<TrackerApi["discardTimer"]>().mockResolvedValue(true);
  updateRunning = vi.fn<TrackerApi["updateRunning"]>().mockResolvedValue(null);
  continueEntry = vi
    .fn<TrackerApi["continueEntry"]>()
    .mockImplementation(async (id) => FakeTrackerApi.view({ id, end_utc_ms: null }));
  createEntry = vi.fn<TrackerApi["createEntry"]>().mockResolvedValue(FakeTrackerApi.view());
  updateEntry = vi.fn<TrackerApi["updateEntry"]>().mockResolvedValue(FakeTrackerApi.view());
  deleteEntry = vi.fn<TrackerApi["deleteEntry"]>().mockResolvedValue(FakeTrackerApi.view());
  restoreEntry = vi.fn<TrackerApi["restoreEntry"]>().mockResolvedValue(FakeTrackerApi.view());
  listRecent = vi.fn<TrackerApi["listRecent"]>().mockImplementation(async (days) => ({
    days: [],
    day_count: days,
    has_more: false,
  }));
  weekTotal = vi.fn<TrackerApi["weekTotal"]>().mockResolvedValue({ minutes: 0 });

  static view(patch: Partial<EntryView> = {}): EntryView {
    return {
      id: 1,
      description: "",
      project_id: null,
      project_name: "No project",
      project_color: "#8A949B",
      tag_ids: [],
      tag_names: [],
      billable: true,
      start_utc_ms: 0,
      end_utc_ms: 60000,
      date: "2026-12-11",
      from: "09:00",
      to: "09:01",
      minutes: 1,
      range_label: "09:00 – 09:01",
      duration_label: "0:01",
      ...patch,
    };
  }
}
