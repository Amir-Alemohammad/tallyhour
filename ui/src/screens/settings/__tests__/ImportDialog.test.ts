import { render } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { ImportStore } from "../../../stores/ImportStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeImportApi } from "../../../stores/__tests__/support/FakeImportApi";
import { DataFixture } from "../../../test/DataFixture";
import { user } from "../../../test/user";
import ImportDialog from "../ImportDialog.svelte";

describe("ImportDialog", () => {
  let api: FakeImportApi;
  let store: ImportStore;
  let onimported: Mock<() => void>;

  beforeEach(() => {
    api = new FakeImportApi();
    onimported = vi.fn<() => void>();
    store = new ImportStore(api, new ToastStore(), onimported);
  });

  it("renders nothing until a file is picked", () => {
    const { queryByRole } = render(ImportDialog, { store });
    expect(queryByRole("dialog")).toBeNull();
  });

  it("asks for the date order before showing figures", async () => {
    api.pick.mockResolvedValue(DataFixture.askingPreview());
    const { getByRole, getByText } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    expect(getByRole("dialog", { name: "Import from Clockify" })).toBeInTheDocument();
    expect(getByText("The first date in the file is 03/04/2026.")).toBeInTheDocument();
    expect(getByText("Pick the date order to see what will be imported.")).toBeInTheDocument();
    expect(getByRole("button", { name: "Import" })).toBeDisabled();
    for (const name of ["Day first (31/12)", "Month first (12/31)"]) {
      expect(getByRole("button", { name })).toHaveAttribute("aria-pressed", "false");
    }
    await user.click(getByRole("button", { name: "Day first (31/12)" }));
    expect(api.preview).toHaveBeenCalledWith("day_first");
  });

  it("names the zone", async () => {
    api.pick.mockResolvedValue(DataFixture.importPreview());
    const { getByText } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    expect(getByText("Clock times are read in Asia/Tehran.")).toBeInTheDocument();
  });

  it("shows the dry run and imports", async () => {
    api.pick.mockResolvedValue(
      DataFixture.importPreview({
        skipped_lines: ["Line 5: the end is not after the start"],
        skipped_more: 5,
      }),
    );
    const { getByRole, getByText } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    expect(getByText("report.csv")).toBeInTheDocument();
    expect(getByText("MM/DD/YYYY · 12-hour")).toBeInTheDocument();
    expect(getByText("Nov 3 – Nov 13, 2026")).toBeInTheDocument();
    expect(getByText("Platform API")).toBeInTheDocument();
    expect(getByText("backend, api")).toBeInTheDocument();
    expect(getByText("Line 5: the end is not after the start")).toBeInTheDocument();
    expect(getByText("… and 5 more")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Import 2 entries" }));
    expect(api.commit).toHaveBeenCalledWith("month_first");
    await vi.waitFor(() => expect(onimported).toHaveBeenCalledTimes(1));
  });

  it("disables the primary button when nothing can be imported", async () => {
    api.pick.mockResolvedValue(
      DataFixture.importPreview({ can_import: false, import_label: "Nothing new to import" }),
    );
    const { getByRole } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    expect(getByRole("button", { name: "Nothing new to import" })).toBeDisabled();
  });

  it("Escape cancels and clears the staged file", async () => {
    const { queryByRole } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    await user.keyboard("{Escape}");
    expect(api.cancel).toHaveBeenCalledTimes(1);
    expect(queryByRole("dialog")).toBeNull();
  });

  it("Cancel closes the dialog", async () => {
    const { getByRole, queryByRole } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    await user.click(getByRole("button", { name: "Cancel" }));
    expect(api.cancel).toHaveBeenCalledTimes(1);
    expect(queryByRole("dialog")).toBeNull();
  });

  it("Close, Cancel and Escape are disabled while the import runs", async () => {
    const { getByRole } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    let release!: (v: ReturnType<typeof DataFixture.importDone>) => void;
    api.commit.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const running = store.confirm();
    await tick();
    expect(getByRole("button", { name: "Close" })).toBeDisabled();
    expect(getByRole("button", { name: "Cancel" })).toBeDisabled();
    await user.keyboard("{Escape}");
    expect(api.cancel).not.toHaveBeenCalled();
    expect(getByRole("dialog")).toBeInTheDocument();
    release(DataFixture.importDone());
    await running;
  });

  it("hides the project, tag and skipped lists when they are empty", async () => {
    api.pick.mockResolvedValue(
      DataFixture.importPreview({ new_projects: [], new_tags: [], skipped_lines: [] }),
    );
    const { queryByText } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    for (const heading of ["New projects", "New tags", "Skipped rows"]) {
      expect(queryByText(heading, { selector: ".lbl" })).toBeNull();
    }
  });

  it("returns focus to the dialog after a failed commit so Escape works", async () => {
    const { getByRole } = render(ImportDialog, { store });
    await store.pick();
    await tick();
    let fail!: (reason: unknown) => void;
    api.commit.mockImplementationOnce(() => new Promise((_, reject) => (fail = reject)));
    await user.click(getByRole("button", { name: "Import 2 entries" }));
    // A browser drops focus from a button that becomes disabled.
    await tick();
    (document.activeElement as HTMLElement).blur();
    fail({ code: "invalid_input", message: "Nothing new to import" });
    await vi.waitFor(() => expect(getByRole("dialog")).toHaveFocus());
    await user.keyboard("{Escape}");
    expect(api.cancel).toHaveBeenCalledTimes(1);
  });
});
