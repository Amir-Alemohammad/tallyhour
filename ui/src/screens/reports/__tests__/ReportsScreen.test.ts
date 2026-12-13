import { render, within } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { CatalogStore } from "../../../stores/CatalogStore";
import { MonthOverrideStore } from "../../../stores/MonthOverrideStore";
import { ExportStore } from "../../../stores/ExportStore";
import { ReportPeriodStore } from "../../../stores/ReportPeriodStore";
import { ReportsStore } from "../../../stores/ReportsStore";
import { ToastStore } from "../../../stores/ToastStore";
import { TrackerStore } from "../../../stores/TrackerStore";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeExportApi } from "../../../stores/__tests__/support/FakeExportApi";
import { FakeMonthOverrideApi } from "../../../stores/__tests__/support/FakeMonthOverrideApi";
import { FakeReportsApi } from "../../../stores/__tests__/support/FakeReportsApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { ReportFixture } from "../../../test/ReportFixture";
import { user } from "../../../test/user";
import ReportsScreen from "../ReportsScreen.svelte";

describe("ReportsScreen", () => {
  let reportsApi: FakeReportsApi;
  let trackerApi: FakeTrackerApi;
  let exportApi: FakeExportApi;
  let props: () => Record<string, unknown>;

  beforeEach(() => {
    reportsApi = new FakeReportsApi();
    trackerApi = new FakeTrackerApi();
    exportApi = new FakeExportApi();
    const toasts = new ToastStore();
    const period = new ReportPeriodStore(reportsApi, toasts);
    const reports = new ReportsStore(reportsApi, period, toasts);
    const overrides = new MonthOverrideStore(new FakeMonthOverrideApi(), toasts, () => undefined);
    const tracker = new TrackerStore(trackerApi, toasts, () => void reports.reload());
    const catalog = new CatalogStore(new FakeCatalogApi(), toasts);
    const exporter = new ExportStore(exportApi, () => reports.scope(), toasts);
    props = () => ({ reports, period, overrides, tracker, catalog, exporter });
  });

  it("loads the default period and switches tabs without refetching", async () => {
    const { findByText, getByText, getByRole, getAllByRole } = render(ReportsScreen, props());
    expect(await findByText("Nov 1 – Nov 30, 2026")).toBeInTheDocument();
    expect(getByText("Hours per day")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Detailed" }));
    expect(getAllByRole("button", { name: "Edit entry" })).toHaveLength(2);
    await user.click(getByRole("button", { name: "Weekly" }));
    expect(getByRole("columnheader", { name: "Nov 2–8" })).toBeInTheDocument();
    expect(getByRole("columnheader", { name: "Project" })).toBeInTheDocument();
    expect(reportsApi.getReport).toHaveBeenCalledTimes(1);
    expect(reportsApi.getReport.mock.calls[0][0].period).toEqual({
      start: "2026-11-01",
      end: "2026-11-30",
    });
  });

  it("shows only the header until the report arrives", async () => {
    reportsApi.getReport.mockReturnValue(new Promise(() => undefined));
    const { getByRole, queryByText, queryByRole } = render(ReportsScreen, props());
    await vi.waitFor(() => expect(reportsApi.getReport).toHaveBeenCalled());
    expect(getByRole("heading", { name: "Reports" })).toBeInTheDocument();
    expect(queryByRole("button", { name: /^Filter by project/ })).toBeNull();
    expect(queryByText("Worked")).toBeNull();
    expect(queryByText("Hours per day")).toBeNull();
  });

  it("shows the empty message", async () => {
    reportsApi.getReport.mockResolvedValue(ReportFixture.view({ empty: true }));
    const { findByText } = render(ReportsScreen, props());
    expect(
      await findByText("No time entries match this period and these filters."),
    ).toBeInTheDocument();
  });

  it("shows more detail rows on request", async () => {
    const { findByText, getByRole } = render(ReportsScreen, props());
    await findByText("Hours per day");
    await user.click(getByRole("button", { name: "Detailed" }));
    await user.click(getByRole("button", { name: "Show 50 more" }));
    await vi.waitFor(() => expect(reportsApi.getReport).toHaveBeenCalledTimes(2));
    expect(reportsApi.getReport.mock.calls[1][0].detail_limit).toBe(100);
  });

  it("edits an entry from the Detailed tab and reloads after saving", async () => {
    const { findByText, getByRole, getAllByRole, queryByRole } = render(ReportsScreen, props());
    await findByText("Hours per day");
    await user.click(getByRole("button", { name: "Detailed" }));
    await user.click(getAllByRole("button", { name: "Edit entry" })[0]);
    expect(getByRole("dialog", { name: "Edit time entry" })).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Save" }));
    await vi.waitFor(() => expect(trackerApi.updateEntry).toHaveBeenCalled());
    expect(trackerApi.updateEntry.mock.calls[0][0]).toBe(1);
    await vi.waitFor(() => expect(reportsApi.getReport).toHaveBeenCalledTimes(2));
    expect(queryByRole("dialog", { name: "Edit time entry" })).toBeNull();
  });

  it("deletes an entry from the Detailed tab and reloads", async () => {
    const { findByText, getByRole, getAllByRole } = render(ReportsScreen, props());
    await findByText("Hours per day");
    await user.click(getByRole("button", { name: "Detailed" }));
    await user.click(getAllByRole("button", { name: "Delete entry" })[1]);
    await vi.waitFor(() => expect(trackerApi.deleteEntry).toHaveBeenCalledWith(2));
    await vi.waitFor(() => expect(reportsApi.getReport).toHaveBeenCalledTimes(2));
  });

  describe("export", () => {
    const nov = { start: "2026-11-01", end: "2026-11-30" };
    const lastWeek = FakeReportsApi.presetViews().find((item) => item.kind === "lastWeek")!;

    async function openChange() {
      const screen = render(ReportsScreen, props());
      await screen.findByText("Hours per day");
      await user.click(screen.getByRole("button", { name: "Export" }));
      await screen.findByRole("dialog", { name: "Export report" });
      await user.click(screen.getByRole("button", { name: /Change/ }));
      return screen;
    }

    it("using the range picker without Export leaves the export dialog closed", async () => {
      const { findByText, getByRole, queryByRole } = render(ReportsScreen, props());
      await findByText("Hours per day");
      await user.click(getByRole("button", { name: /Nov 1 – Nov 30, 2026/ }));
      await user.click(getByRole("button", { name: lastWeek.label }));
      await user.click(getByRole("button", { name: "Apply" }));
      await vi.waitFor(() => expect(reportsApi.getReport).toHaveBeenCalledTimes(2));
      await user.click(getByRole("button", { name: /Nov 1 – Nov 30, 2026/ }));
      await user.click(getByRole("button", { name: "Cancel" }));
      expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
      expect(queryByRole("dialog", { name: "Export report" })).toBeNull();
      expect(exportApi.preview).not.toHaveBeenCalled();
    });

    it("Export opens the dialog for the current scope", async () => {
      const { findByText, getByRole, findByRole } = render(ReportsScreen, props());
      await findByText("Nov 1 – Nov 30, 2026");
      await user.click(getByRole("button", { name: "Export" }));
      expect(await findByRole("dialog", { name: "Export report" })).toBeInTheDocument();
      expect(exportApi.preview).toHaveBeenLastCalledWith(
        expect.objectContaining({ period: nov, group_by: "project" }),
      );
    });

    it("Change opens the range picker and returns to the dialog with the new period", async () => {
      reportsApi.getReport.mockImplementation(async (query) =>
        ReportFixture.view({
          period:
            query.period.start === lastWeek.period.start
              ? lastWeek.period
              : ReportFixture.view().period,
        }),
      );
      const { getByRole, queryByRole, findByRole } = await openChange();
      expect(queryByRole("dialog", { name: "Export report" })).toBeNull();
      expect(getByRole("dialog", { name: "Pick a period" })).toBeInTheDocument();
      await user.click(getByRole("button", { name: lastWeek.label }));
      await user.click(getByRole("button", { name: "Apply" }));
      const dialog = await findByRole("dialog", { name: "Export report" });
      expect(
        await within(dialog).findByText(new RegExp(lastWeek.period.label)),
      ).toBeInTheDocument();
      expect(exportApi.preview).toHaveBeenLastCalledWith(
        expect.objectContaining({
          period: { start: lastWeek.period.start, end: lastWeek.period.end },
        }),
      );
    });

    it("cancelling the range picker also returns to the dialog", async () => {
      const { getByRole, queryByRole, findByRole } = await openChange();
      expect(getByRole("dialog", { name: "Pick a period" })).toBeInTheDocument();
      await user.click(getByRole("button", { name: "Cancel" }));
      expect(await findByRole("dialog", { name: "Export report" })).toBeInTheDocument();
      expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
      expect(exportApi.preview).toHaveBeenLastCalledWith(expect.objectContaining({ period: nov }));
    });
  });
});
