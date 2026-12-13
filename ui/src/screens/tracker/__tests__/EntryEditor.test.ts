import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { EntryForm } from "../../../services/EntryForm";
import { CatalogStore } from "../../../stores/CatalogStore";
import { ToastStore } from "../../../stores/ToastStore";
import { TrackerStore } from "../../../stores/TrackerStore";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { user } from "../../../test/user";
import EntryEditor from "../EntryEditor.svelte";

describe("EntryEditor", () => {
  it("renders the add branch and saves through saveEdit(null, ...)", async () => {
    const trackerApi = new FakeTrackerApi();
    const toasts = new ToastStore();
    const tracker = new TrackerStore(trackerApi, toasts);
    const catalog = new CatalogStore(new FakeCatalogApi(), toasts);
    const { findByRole, getByRole } = render(EntryEditor, { tracker, catalog });
    tracker.openAdd(EntryForm.blank("2026-12-08", "09:00", "10:00", null, true));
    expect(await findByRole("dialog", { name: "Add time" })).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Save" }));
    expect(trackerApi.createEntry).toHaveBeenCalledWith(expect.anything(), {
      date: "2026-12-08",
      from: "09:00",
      to: "10:00",
    });
    expect(trackerApi.updateEntry).not.toHaveBeenCalled();
  });
});
