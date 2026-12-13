import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import Toast from "../../../components/Toast.svelte";
import { ToastStore } from "../../../stores/ToastStore";
import { TrackerStore } from "../../../stores/TrackerStore";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { user } from "../../../test/user";
import type { RecentEntries as Recent } from "../../../types/generated/RecentEntries";
import RecentEntries from "../RecentEntries.svelte";

const api = new FakeTrackerApi();
const view = FakeTrackerApi.view;

const RECENT_FIXTURE: Recent = {
  day_count: 14,
  has_more: true,
  days: [
    {
      date: "2026-12-11",
      label: "Today · Fri, Dec 11",
      total_minutes: 270,
      total_label: "4:30",
      entries: [
        view({ id: 1, description: "Spec", range_label: "09:00 – 11:00", duration_label: "2:00" }),
        view({ id: 2, description: "", tag_names: ["a", "b"], duration_label: "2:30" }),
      ],
    },
    {
      date: "2026-12-10",
      label: "Thu, Dec 10",
      total_minutes: 45,
      total_label: "0:45",
      entries: [view({ id: 3, description: "Review", billable: false, duration_label: "0:45" })],
    },
  ],
};

async function renderList(recent: Recent) {
  api.listRecent.mockResolvedValue(recent);
  const toasts = new ToastStore();
  const tracker = new TrackerStore(api, toasts);
  await tracker.load();
  const result = render(RecentEntries, { tracker });
  const toast = render(Toast, { store: toasts });
  return { ...result, toast, tracker };
}

describe("RecentEntries", () => {
  beforeEach(() => vi.clearAllMocks());

  it("lists day groups with totals and row details", async () => {
    const { getByText, getAllByRole, getAllByLabelText } = await renderList(RECENT_FIXTURE);
    expect(getByText("Today · Fri, Dec 11")).toBeInTheDocument();
    expect(getByText("4:30")).toBeInTheDocument();
    expect(getAllByRole("button", { name: "Continue this entry" })).toHaveLength(3);
    expect(getByText("09:00 – 11:00")).toBeInTheDocument();
    expect(getByText("(no description)")).toBeInTheDocument();
    expect(getByText("a, b")).toBeInTheDocument();
    expect(getAllByLabelText("Billable")).toHaveLength(2);
    expect(getAllByLabelText("Not billable")).toHaveLength(1);
  });

  it("shows the empty state and hides show more without has_more", async () => {
    const empty = await renderList({ days: [], day_count: 14, has_more: false });
    expect(
      empty.getByText("No time in the last 14 days. Start the timer or add time by hand."),
    ).toBeInTheDocument();
    expect(empty.queryByRole("button", { name: "Show 14 more days" })).toBeNull();
  });

  it("show more loads further days", async () => {
    const { getByRole } = await renderList(RECENT_FIXTURE);
    await user.click(getByRole("button", { name: "Show 14 more days" }));
    expect(api.listRecent).toHaveBeenLastCalledWith(28);
  });

  it("continue starts the entry", async () => {
    const { getAllByRole } = await renderList(RECENT_FIXTURE);
    await user.click(getAllByRole("button", { name: "Continue this entry" })[0]);
    expect(api.continueEntry).toHaveBeenCalledWith(1);
  });

  it("edit opens the dialog state", async () => {
    const { getAllByRole, tracker } = await renderList(RECENT_FIXTURE);
    await user.click(getAllByRole("button", { name: "Edit entry" })[2]);
    let editing: number | undefined;
    tracker.editing.subscribe((e) => (editing = e?.id))();
    expect(editing).toBe(3);
  });

  it("delete removes the entry and offers Undo", async () => {
    const deleted = view({ id: 2, start_utc_ms: 1000, end_utc_ms: 5000 });
    api.deleteEntry.mockResolvedValue(deleted);
    const { getAllByRole, findByText, getByRole } = await renderList(RECENT_FIXTURE);
    await user.click(getAllByRole("button", { name: "Delete entry" })[1]);
    expect(api.deleteEntry).toHaveBeenCalledWith(2);
    expect(await findByText("Entry deleted")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Undo" }));
    expect(api.restoreEntry).toHaveBeenCalledWith(expect.anything(), 1000, 5000);
  });
});
