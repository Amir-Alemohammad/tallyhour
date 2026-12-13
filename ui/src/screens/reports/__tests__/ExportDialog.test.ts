import { render, within } from "@testing-library/svelte";
import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { EMPTY_FILTER } from "../../../constants/reports";
import { ExportStore } from "../../../stores/ExportStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeExportApi } from "../../../stores/__tests__/support/FakeExportApi";
import { ExportFixture } from "../../../test/ExportFixture";
import { user } from "../../../test/user";
import type { GroupBy } from "../../../types/generated/GroupBy";
import ExportDialog from "../ExportDialog.svelte";

describe("ExportDialog", () => {
  const scope = {
    period: { start: "2026-11-01", end: "2026-11-30" },
    filter: EMPTY_FILTER,
    group_by: "project" as GroupBy,
  };
  let api: FakeExportApi;
  let store: ExportStore;
  let toasts: ToastStore;
  const onchangeperiod = vi.fn();

  async function mount(groupBy: GroupBy = "project") {
    await store.show();
    return render(ExportDialog, {
      store,
      periodLabel: "Nov 1 – Nov 30, 2026",
      groupBy,
      onchangeperiod,
    });
  }

  beforeEach(() => {
    onchangeperiod.mockClear();
    api = new FakeExportApi();
    toasts = new ToastStore();
    store = new ExportStore(api, () => scope, toasts);
  });

  it("shows the choices, the period and the page preview", async () => {
    const { getByRole, getByText } = await mount();
    await vi.waitFor(() => expect(getByText("Salary due")).toBeInTheDocument());
    expect(getByRole("dialog", { name: "Export report" })).toBeInTheDocument();
    expect(
      within(getByRole("group", { name: "Format" })).getByRole("button", { name: "PDF" }),
    ).toHaveAttribute("aria-pressed", "true");
    expect(
      within(getByRole("group", { name: "Report" })).getByRole("button", {
        name: "Salary statement",
      }),
    ).toHaveAttribute("aria-pressed", "true");
    expect(getByText("tallyhour-salary-statement-2026-11-01_2026-11-30.pdf")).toHaveClass("mono");
    expect(getByText("To: Sam Lee")).toBeInTheDocument();
    expect(getByText("Employee signature")).toBeInTheDocument();
    expect(getByRole("button", { name: "Download PDF" })).toBeEnabled();
  });

  it("switches to a text preview for CSV", async () => {
    const { getByRole, findByText } = await mount();
    api.preview.mockResolvedValue(
      ExportFixture.preview({
        page: null,
        text: "Project,Entries,Hours,Decimal hours,Share\n",
        file_name: "x.csv",
      }),
    );
    await user.click(getByRole("button", { name: "CSV" }));
    expect(await findByText(/Project,Entries,Hours,Decimal hours,Share/)).toBeInTheDocument();
    expect(getByRole("button", { name: "Download CSV" })).toBeInTheDocument();
  });

  it("the kind's own section is checked and locked; the groups label follows group-by", async () => {
    api.preview.mockResolvedValue(ExportFixture.preview({ locked: "groups" }));
    const { findByRole, getByRole } = await mount("tag");
    const groups = await findByRole("checkbox", { name: "Hours by tag" });
    expect(groups).toBeChecked();
    expect(groups).toBeDisabled();
    await user.click(groups);
    expect(groups).toBeChecked();
    expect(api.preview).toHaveBeenCalledTimes(1);
    await user.click(getByRole("checkbox", { name: "Every time entry" }));
    expect(api.preview).toHaveBeenLastCalledWith(
      expect.objectContaining({ options: expect.objectContaining({ entries: true }) }),
    );
  });

  it("Change, Close and Download", async () => {
    const { getByRole, getAllByRole, queryByRole } = await mount();
    await user.click(getByRole("button", { name: /Change/ }));
    expect(onchangeperiod).toHaveBeenCalled();
    await user.click(getByRole("button", { name: "Download PDF" }));
    expect(api.save).toHaveBeenCalled();
    expect(get(toasts.current)?.text).toBe(
      "Saved tallyhour-salary-statement-2026-11-01_2026-11-30.pdf",
    );
    expect(queryByRole("dialog", { name: "Export report" })).toBeNull();
    await store.show();
    await user.click(getAllByRole("button", { name: "Close" })[0]);
    expect(queryByRole("dialog", { name: "Export report" })).toBeNull();
  });
});
