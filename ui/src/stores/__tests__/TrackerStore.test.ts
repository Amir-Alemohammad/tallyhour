import { get } from "svelte/store";
import { AppClock } from "../../services/AppClock";
import { EntryForm } from "../../services/EntryForm";
import { ZoneClock } from "../../services/ZoneClock";
import { ClockScope } from "../../test/ClockScope";
import { Instants } from "../../test/Instants";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { EntryFields } from "../../types/generated/EntryFields";
import type { SpanInput } from "../../types/generated/SpanInput";
import { ToastStore } from "../ToastStore";
import { TrackerStore } from "../TrackerStore";
import { FakeCatalogApi } from "./support/FakeCatalogApi";
import { FakeTrackerApi } from "./support/FakeTrackerApi";

const view = FakeTrackerApi.view;
const PROJECT_PLATFORM = FakeCatalogApi.project();
const FIELDS: EntryFields = { description: "Spec", project_id: 1, tag_ids: [2], billable: true };
const SPAN: SpanInput = { date: "2026-12-11", from: "09:00", to: "10:00" };

const FORM = EntryForm.blank("2026-12-08", "09:00", "10:00", null, true);

describe("TrackerStore", () => {
  let api: FakeTrackerApi;
  let toasts: ToastStore;
  let store: TrackerStore;
  let onchange: ReturnType<typeof vi.fn<() => void>>;

  beforeEach(() => {
    onchange = vi.fn<() => void>();
    api = new FakeTrackerApi();
    toasts = new ToastStore();
    store = new TrackerStore(api, toasts, onchange, () => new Date(2026, 11, 13, 12, 0));
  });

  it("resetManualDate moves the manual date to today in the new zone, keeping the times", () => {
    const scope = new ClockScope();
    vi.useFakeTimers({ now: Instants.at("2026-11-30T22:45:00Z") });
    try {
      scope.enter("America/Los_Angeles");
      const zoned = new TrackerStore(api, toasts, onchange);
      expect(get(zoned.manual).date).toBe("2026-11-30");
      AppClock.use(new ZoneClock("Asia/Tehran"));
      zoned.resetManualDate();
      expect(get(zoned.manual)).toEqual({ date: "2026-12-01", from: "09:00", to: "10:00" });
    } finally {
      scope.leave();
      vi.useRealTimers();
    }
  });

  it("starts with today and the default times in manual mode", () => {
    expect(get(store.manual)).toEqual({ date: "2026-12-13", from: "09:00", to: "10:00" });
    expect(get(store.mode)).toBe("timer");
  });

  it("load adopts the running entry's fields as the draft", async () => {
    api.getRunning.mockResolvedValue(
      view({
        description: "Export spec",
        project_id: 1,
        tag_ids: [2],
        billable: true,
        end_utc_ms: null,
      }),
    );
    api.weekTotal.mockResolvedValue({ seconds: 5400 });
    await store.load();
    expect(get(store.draft)).toEqual({
      description: "Export spec",
      project_id: 1,
      tag_ids: [2],
      billable: true,
    });
    expect(get(store.running)).not.toBeNull();
    expect(get(store.weekSeconds)).toBe(5400);
    expect(api.listRecent).toHaveBeenCalledWith(14);
  });

  it("start runs once even when triggered twice", async () => {
    store.setDescription("Spec");
    await Promise.all([store.start(), store.start()]);
    expect(api.startTimer).toHaveBeenCalledOnce();
    expect(get(store.running)).not.toBeNull();
  });

  it("stop toasts the saved time and clears only the description", async () => {
    await store.setProject(PROJECT_PLATFORM);
    await store.toggleTag(2);
    await store.start();
    api.stopTimer.mockResolvedValue(view({ duration_label: "1:24", project_name: "Platform API" }));
    await store.stop();
    expect(get(toasts.current)?.text).toBe("Saved 1:24 on Platform API");
    expect(get(store.draft)).toMatchObject({ description: "", project_id: 1, tag_ids: [2] });
    expect(get(store.running)).toBeNull();
    expect(api.listRecent).toHaveBeenCalled();
  });

  it("discard toasts and keeps the draft", async () => {
    store.setDescription("Keep me");
    await store.start();
    await store.discard();
    expect(get(toasts.current)?.text).toBe("Running entry discarded");
    expect(get(store.running)).toBeNull();
    expect(get(store.draft).description).toBe("Keep me");
  });

  it("edits while running go to updateRunning; idle edits stay local", async () => {
    await store.setDescription("Idle");
    expect(api.updateRunning).not.toHaveBeenCalled();
    await store.start();
    await store.setDescription("Renamed");
    expect(api.updateRunning).toHaveBeenCalledWith(
      expect.objectContaining({ description: "Renamed" }),
    );
  });

  it("a committed edit of the running entry reloads the views", async () => {
    await store.start();
    onchange.mockClear();
    api.updateRunning.mockResolvedValue(view({ description: "Renamed", end_utc_ms: null }));
    await store.setDescription("Renamed");
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("a refused edit of the running entry does not reload the views", async () => {
    await store.start();
    onchange.mockClear();
    api.updateRunning.mockRejectedValue({ code: "invalid_input", message: "No" });
    await store.setDescription("Renamed");
    expect(onchange).not.toHaveBeenCalled();
  });

  it("an edit the backend ignores does not reload the views", async () => {
    await store.start();
    onchange.mockClear();
    api.updateRunning.mockResolvedValue(null);
    await store.setDescription("Renamed");
    expect(onchange).not.toHaveBeenCalled();
  });

  it("an idle edit does not reload the views", async () => {
    await store.setDescription("Idle");
    expect(onchange).not.toHaveBeenCalled();
  });

  it("load clears the description after the timer was stopped elsewhere", async () => {
    api.getRunning.mockResolvedValue(view({ description: "Old work", end_utc_ms: null }));
    await store.load();
    api.getRunning.mockResolvedValue(null);
    await store.load();
    expect(get(store.running)).toBeNull();
    expect(get(store.draft).description).toBe("");
  });

  it("load keeps the draft being typed while no timer ever ran", async () => {
    await store.setDescription("Next task");
    await store.load();
    expect(get(store.draft).description).toBe("Next task");
  });

  it("toggles tags and billable in the draft", async () => {
    await store.toggleTag(2);
    await store.toggleTag(3);
    await store.toggleTag(2);
    await store.toggleBillable();
    expect(get(store.draft)).toMatchObject({ tag_ids: [3], billable: false });
  });

  it("picking a project applies its billable default; no project keeps billable", async () => {
    await store.setProject({ ...PROJECT_PLATFORM, billable_default: false });
    expect(get(store.draft).billable).toBe(false);
    await store.setProject(null);
    expect(get(store.draft)).toMatchObject({ billable: false, project_id: null });
  });

  it("manual add validates times before calling the API", async () => {
    store.setMode("manual");
    store.setManual({ from: "9:3x" });
    await store.addManual();
    expect(api.createEntry).not.toHaveBeenCalled();
    expect(get(toasts.current)?.text).toBe("Check the date and times");
    store.setManual({ date: "2026-12-11", from: "09:00", to: "10:00" });
    api.createEntry.mockResolvedValue(view({ duration_label: "1:00" }));
    await store.addManual();
    expect(api.createEntry).toHaveBeenCalledWith(expect.anything(), SPAN);
    expect(get(toasts.current)?.text).toBe("Added 1:00");
  });

  it("a double activation of manual add creates one entry", async () => {
    store.setManual({ date: "2026-12-11", from: "09:00", to: "10:00" });
    await Promise.all([store.addManual(), store.addManual()]);
    expect(api.createEntry).toHaveBeenCalledTimes(1);
  });

  it("manual add clears the description", async () => {
    store.setDescription("Once");
    await store.addManual();
    expect(get(store.draft).description).toBe("");
  });

  it("continue switches to timer mode and toasts", async () => {
    store.setMode("manual");
    await store.continueEntry(view({ id: 5, description: "Spec" }));
    expect(api.continueEntry).toHaveBeenCalledWith(5);
    expect(get(store.mode)).toBe("timer");
    expect(get(store.running)).not.toBeNull();
    expect(get(store.draft).description).toBe("Spec");
    expect(get(toasts.current)?.text).toBe("Timer started");
  });

  it("tells its owner after an edit, a delete and an undo", async () => {
    const onchange = vi.fn();
    const owned = new TrackerStore(api, toasts, onchange);
    const gone = view({ id: 9, start_utc_ms: 1000, end_utc_ms: 61000 });
    api.deleteEntry.mockResolvedValue(gone);
    await owned.saveEdit(1, FIELDS, SPAN, false);
    await owned.deleteEntry(gone);
    expect(onchange).toHaveBeenCalledTimes(2);
    get(toasts.current)!.action!.run();
    await vi.waitFor(() => expect(onchange).toHaveBeenCalledTimes(3));
  });

  it("delete offers Undo that restores the same times", async () => {
    const gone = view({ id: 9, start_utc_ms: 1000, end_utc_ms: 61000, description: "Spec" });
    api.deleteEntry.mockResolvedValue(gone);
    await store.deleteEntry(gone);
    expect(get(toasts.current)?.text).toBe("Entry deleted");
    get(toasts.current)!.action!.run();
    await vi.waitFor(() =>
      expect(api.restoreEntry).toHaveBeenCalledWith(
        expect.objectContaining({ description: "Spec" }),
        1000,
        61000,
      ),
    );
  });

  it("saveEdit sends the span only when it changed", async () => {
    await store.saveEdit(4, FIELDS, SPAN, false);
    expect(api.updateEntry).toHaveBeenLastCalledWith(4, FIELDS, null);
    expect(get(toasts.current)?.text).toBe("Entry updated");
    await store.saveEdit(4, FIELDS, SPAN, true);
    expect(api.updateEntry).toHaveBeenLastCalledWith(4, FIELDS, SPAN);
  });

  it("saveEdit without an id creates the entry and closes the dialog", async () => {
    store.openEdit(view());
    await store.saveEdit(null, FIELDS, SPAN, true);
    expect(api.createEntry).toHaveBeenCalledWith(FIELDS, SPAN);
    expect(get(toasts.current)?.text).toBe("Entry added");
    expect(get(store.editing)).toBeNull();
  });

  it("a failed save keeps the dialog open", async () => {
    store.openEdit(view());
    api.updateEntry.mockRejectedValue({ code: "database", message: "database error: locked" });
    await store.saveEdit(4, FIELDS, SPAN, true);
    expect(get(store.editing)).not.toBeNull();
  });

  it("show more asks for 28 days", async () => {
    api.listRecent.mockImplementation(async (days) => ({
      days: [],
      day_count: days,
      has_more: true,
    }));
    await store.load();
    await store.showMore();
    expect(api.listRecent).toHaveBeenLastCalledWith(28);
  });

  it("API errors become toasts", async () => {
    api.startTimer.mockRejectedValue({ code: "database", message: "database error: locked" });
    await store.start();
    expect(get(toasts.current)?.text).toBe("Something went wrong. Try again.");
  });

  it("a server invalid_input shows the server's message", async () => {
    api.updateEntry.mockRejectedValue({
      code: "invalid_input",
      message: "that time does not exist on this date",
    });
    await store.saveEdit(4, FIELDS, SPAN, true);
    expect(get(toasts.current)?.text).toBe("that time does not exist on this date");
  });

  it("a second start after the first resolved does nothing", async () => {
    await store.start();
    await store.start();
    expect(api.startTimer).toHaveBeenCalledOnce();
  });

  it("show more does nothing when the server has no more days", async () => {
    await store.load();
    await store.showMore();
    expect(api.listRecent).toHaveBeenCalledTimes(1);
  });

  it("show more adopts the server's clamped day count", async () => {
    api.listRecent.mockImplementation(async (days) => ({
      days: [],
      day_count: Math.min(days, 20),
      has_more: true,
    }));
    await store.load();
    await store.showMore();
    await store.showMore();
    expect(api.listRecent).toHaveBeenLastCalledWith(34);
    expect(api.listRecent).toHaveBeenNthCalledWith(2, 28);
  });

  it("openAdd and closeEdit drive the add dialog state", () => {
    store.openAdd(FORM);
    expect(get(store.adding)).toEqual(FORM);
    store.openEdit(view());
    expect(get(store.adding)).toBeNull();
    store.openAdd(FORM);
    expect(get(store.editing)).toBeNull();
    store.closeEdit();
    expect(get(store.adding)).toBeNull();
    expect(get(store.editing)).toBeNull();
  });

  it("saving an added entry creates it and fires onchange", async () => {
    store.openAdd(FORM);
    await store.saveEdit(null, EntryForm.fields(FORM), EntryForm.span(FORM), true);
    expect(api.createEntry).toHaveBeenCalledWith(EntryForm.fields(FORM), {
      date: "2026-12-08",
      from: "09:00",
      to: "10:00",
    });
    expect(onchange).toHaveBeenCalledTimes(1);
    expect(get(store.adding)).toBeNull();
  });

  it("a failed add-save keeps the add dialog open and fires no onchange", async () => {
    store.openAdd(FORM);
    api.createEntry.mockRejectedValue({ code: "database", message: "database error: locked" });
    await store.saveEdit(null, EntryForm.fields(FORM), EntryForm.span(FORM), true);
    expect(get(store.adding)).toEqual(FORM);
    expect(onchange).not.toHaveBeenCalled();
  });

  it("fires onchange after start", async () => {
    await store.start();
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("fires onchange after stop of a running entry", async () => {
    api.getRunning.mockResolvedValue(view({ end_utc_ms: null }));
    await store.load();
    await store.stop();
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("fires onchange after discard of a running entry", async () => {
    api.getRunning.mockResolvedValue(view({ end_utc_ms: null }));
    await store.load();
    await store.discard();
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("fires onchange after a manual add", async () => {
    await store.addManual();
    expect(onchange).toHaveBeenCalledTimes(1);
  });

  it("fires onchange after continueEntry, and once more per committed edit", async () => {
    await store.continueEntry(view());
    expect(onchange).toHaveBeenCalledTimes(1);
    api.updateRunning.mockResolvedValue(view({ end_utc_ms: null }));
    await store.setDescription("committed");
    expect(onchange).toHaveBeenCalledTimes(2);
  });

  it("does not fire onchange when stop fails", async () => {
    api.getRunning.mockResolvedValue(view({ end_utc_ms: null }));
    await store.load();
    api.stopTimer.mockRejectedValue({ code: "database", message: "database error: locked" });
    await store.stop();
    expect(onchange).not.toHaveBeenCalled();
  });

  it("does not fire onchange when a timer action fails", async () => {
    api.startTimer.mockRejectedValue({ code: "database", message: "database error: locked" });
    await store.start();
    expect(onchange).not.toHaveBeenCalled();
  });
});
