import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { EntryForm } from "../../../services/EntryForm";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { user } from "../../../test/user";
import EntryDialog from "../EntryDialog.svelte";

const E = FakeTrackerApi.view({
  id: 3,
  description: "Spec",
  project_id: 1,
  tag_ids: [3],
  billable: true,
  date: "2026-12-11",
  from: "09:00",
  to: "11:00",
  duration_label: "2:00",
});
const PROJECTS = [
  FakeCatalogApi.project({ id: 1, name: "Platform API", billable_default: true }),
  FakeCatalogApi.project({ id: 2, name: "Research", billable_default: false }),
];
const TAGS = [
  { id: 3, name: "backend" },
  { id: 4, name: "ops" },
];

function renderDialog(entry: typeof E | null, onsave = vi.fn()) {
  const initial = entry
    ? EntryForm.fromEntry(entry)
    : EntryForm.blank("2026-12-11", "09:00", "10:00", null, true);
  return render(EntryDialog, {
    entry,
    initial,
    projects: PROJECTS,
    tags: TAGS,
    onsave,
    ondelete: vi.fn(),
    onclose: vi.fn(),
  });
}

describe("EntryDialog", () => {
  it("a description-only change keeps the span unchanged", async () => {
    const onsave = vi.fn();
    const { getByRole, getByLabelText } = renderDialog(E, onsave);
    expect(getByRole("dialog", { name: "Edit time entry" })).toBeInTheDocument();
    await user.clear(getByLabelText("Description"));
    await user.type(getByLabelText("Description"), "Renamed");
    await user.click(getByRole("button", { name: "Save" }));
    expect(onsave).toHaveBeenCalledWith(
      expect.objectContaining({ description: "Renamed" }),
      expect.anything(),
      false,
    );
  });

  it("changing To updates the duration and marks the span changed", async () => {
    const onsave = vi.fn();
    const { getByRole, getByLabelText, getByText } = renderDialog(E, onsave);
    expect(getByText("2:00")).toBeInTheDocument();
    await user.clear(getByLabelText("To"));
    await user.type(getByLabelText("To"), "1130");
    await user.tab();
    expect(getByText("2:30")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Save" }));
    expect(onsave).toHaveBeenCalledWith(
      expect.anything(),
      { date: "2026-12-11", from: "09:00", to: "11:30" },
      true,
    );
  });

  it("shows the stored duration while the span is unchanged (a 26 h entry)", async () => {
    const long = FakeTrackerApi.view({ ...E, from: "09:00", to: "11:00", duration_label: "26:00" });
    const { getByText, getByLabelText } = renderDialog(long);
    expect(getByText("26:00")).toBeInTheDocument();
    await user.clear(getByLabelText("To"));
    await user.type(getByLabelText("To"), "1130");
    await user.tab();
    expect(getByText("2:30")).toBeInTheDocument();
  });

  it("toggles tags and picks a project's billable default", async () => {
    const onsave = vi.fn();
    const { getByRole, getByLabelText } = renderDialog(E, onsave);
    await user.click(getByRole("button", { name: "ops" }));
    await user.click(getByRole("button", { name: /^Project:/ }));
    await user.click(getByRole("option", { name: /Research/ }));
    expect(getByLabelText("Billable")).not.toBeChecked();
    await user.click(getByRole("button", { name: "Save" }));
    expect(onsave).toHaveBeenCalledWith(
      { description: "Spec", project_id: 2, tag_ids: [3, 4], billable: false },
      expect.anything(),
      false,
    );
  });

  it("Add mode is titled Add time and has no Delete", () => {
    const { getByRole, queryByRole } = renderDialog(null);
    expect(getByRole("dialog", { name: "Add time" })).toBeInTheDocument();
    expect(queryByRole("button", { name: "Delete" })).toBeNull();
  });

  it("Edit mode Delete and Cancel call back", async () => {
    const ondelete = vi.fn();
    const onclose = vi.fn();
    const { getByRole } = render(EntryDialog, {
      entry: E,
      initial: EntryForm.fromEntry(E),
      projects: PROJECTS,
      tags: TAGS,
      onsave: vi.fn(),
      ondelete,
      onclose,
    });
    await user.click(getByRole("button", { name: "Delete" }));
    expect(ondelete).toHaveBeenCalled();
    await user.click(getByRole("button", { name: "Cancel" }));
    expect(onclose).toHaveBeenCalled();
  });
});
