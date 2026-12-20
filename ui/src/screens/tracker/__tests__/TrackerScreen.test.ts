import { render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CatalogStore } from "../../../stores/CatalogStore";
import { Ticker } from "../../../stores/Ticker";
import { ToastStore } from "../../../stores/ToastStore";
import { TrackerStore } from "../../../stores/TrackerStore";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { FakeZoneApi } from "../../../stores/__tests__/support/FakeZoneApi";
import { ZoneStore } from "../../../stores/ZoneStore";
import type { ProjectView } from "../../../types/generated/ProjectView";
import { user } from "../../../test/user";
import TrackerScreen from "../TrackerScreen.svelte";

const trackerApi = new FakeTrackerApi();
const catalogApi = new FakeCatalogApi();
const view = FakeTrackerApi.view;

function renderScreen(zone = new ZoneStore(new FakeZoneApi(), new ToastStore())) {
  const toasts = new ToastStore();
  const tracker = new TrackerStore(trackerApi, toasts);
  const catalog = new CatalogStore(catalogApi, toasts);
  void catalog.load();
  void tracker.load();
  return render(TrackerScreen, { tracker, catalog, ticker: new Ticker(), zone });
}

describe("TrackerScreen", () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.setSystemTime(new Date("2026-12-11T10:24:05"));
    vi.clearAllMocks();
    const projects: ProjectView[] = [FakeCatalogApi.project()];
    catalogApi.listProjects.mockImplementation(async () => [...projects]);
    catalogApi.createProject.mockImplementation(async (name) => {
      const created = FakeCatalogApi.project({ id: 2, name });
      projects.push(created);
      return created;
    });
    catalogApi.listTags.mockResolvedValue([{ id: 3, name: "backend" }]);
    trackerApi.getRunning.mockResolvedValue(null);
    trackerApi.weekTotal.mockResolvedValue({ seconds: 0 });
  });
  afterEach(() => vi.useRealTimers());

  it("shows Times in Asia/Tehran when not system", async () => {
    const zone = new ZoneStore(new FakeZoneApi(), new ToastStore());
    await zone.choose("Asia/Tehran");
    const { getByText } = renderScreen(zone);
    expect(getByText("Times in Asia/Tehran")).toBeInTheDocument();
  });

  it("hides the label for system", async () => {
    const zone = new ZoneStore(new FakeZoneApi(), new ToastStore());
    await zone.load();
    const { queryByText } = renderScreen(zone);
    expect(queryByText(/^Times in/)).toBeNull();
  });

  it("idle bar shows 0:00:00 and starts with Enter", async () => {
    const { getByRole, getAllByText } = renderScreen();
    // The idle timer and the empty "This week" total both read 0:00:00.
    expect(getAllByText("0:00:00")).toHaveLength(2);
    await user.type(getByRole("textbox", { name: "What are you working on?" }), "Spec{Enter}");
    expect(trackerApi.startTimer).toHaveBeenCalledWith(
      expect.objectContaining({ description: "Spec" }),
    );
  });

  it("a running entry loaded at start-up shows elapsed time from its start, Stop and Discard", async () => {
    trackerApi.getRunning.mockResolvedValue(
      view({ start_utc_ms: Date.now() - 5_045_000, end_utc_ms: null }),
    );
    const { findAllByText, getByRole } = renderScreen();
    // The running timer and the "This week" total (running time only) both read 1:24:05.
    expect(await findAllByText("1:24:05")).toHaveLength(2);
    expect(getByRole("button", { name: "Stop" })).toBeInTheDocument();
    expect(getByRole("button", { name: "Discard running entry" })).toBeInTheDocument();
  });

  it("This week adds the running minutes live", async () => {
    trackerApi.weekTotal.mockResolvedValue({ seconds: 1820 * 60 });
    trackerApi.getRunning.mockResolvedValue(
      view({ start_utc_ms: Date.now() - 84 * 60_000, end_utc_ms: null }),
    );
    const { findByText } = renderScreen();
    expect(await findByText("31:44:00")).toBeInTheDocument();
  });

  it("This week ignores a timer started before Monday (it belongs to last week)", async () => {
    trackerApi.weekTotal.mockResolvedValue({ seconds: 600 * 60 });
    vi.setSystemTime(new Date("2026-12-07T01:30:00"));
    trackerApi.getRunning.mockResolvedValue(
      view({ start_utc_ms: new Date("2026-12-06T22:00:00").getTime(), end_utc_ms: null }),
    );
    const { findByText } = renderScreen();
    expect(await findByText("10:00:00")).toBeInTheDocument();
  });

  it("project popover offers create only without an exact match and selects the new project", async () => {
    const { getByRole, queryByRole, getByPlaceholderText } = renderScreen();
    await user.click(getByRole("button", { name: /Project/ }));
    await user.type(getByPlaceholderText("Find or create project…"), "Res");
    await user.click(getByRole("button", { name: "+ Create “Res”" }));
    expect(catalogApi.createProject).toHaveBeenCalledWith("Res");
    await user.click(getByRole("button", { name: /Res/ }));
    await user.type(getByPlaceholderText("Find or create project…"), "platform api");
    expect(queryByRole("button", { name: /\+ Create/ })).toBeNull();
  });

  it("tag popover toggles a tag and shows the count", async () => {
    const { getByRole, findByRole } = renderScreen();
    await user.click(getByRole("button", { name: "Tags" }));
    await user.click(await findByRole("button", { name: /backend/ }));
    expect(getByRole("button", { name: "Tags" })).toHaveTextContent("1");
  });

  it("manual mode shows the span and adds it", async () => {
    const { getByRole, getByText } = renderScreen();
    await user.click(getByRole("button", { name: "Manual entry mode" }));
    expect(getByText("1:00")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Add" }));
    expect(trackerApi.createEntry).toHaveBeenCalledWith(expect.anything(), {
      date: "2026-12-11",
      from: "09:00",
      to: "10:00",
    });
  });

  it("editing a recent entry saves through the dialog and closes it", async () => {
    trackerApi.listRecent.mockResolvedValue({
      day_count: 14,
      has_more: false,
      days: [
        {
          date: "2026-12-11",
          label: "Today · Fri, Dec 11",
          total_minutes: 150,
          total_label: "2:30",
          entries: [view({ id: 9, description: "Spec", duration_label: "2:30" })],
        },
      ],
    });
    const { findByRole, getByRole, queryByRole } = renderScreen();
    await user.click(await findByRole("button", { name: "Edit entry" }));
    await user.click(getByRole("button", { name: "Save" }));
    expect(trackerApi.updateEntry).toHaveBeenCalledWith(9, expect.anything(), null);
    await vi.waitFor(() => expect(queryByRole("dialog", { name: "Edit time entry" })).toBeNull());
  });
});
