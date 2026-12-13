import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { DETAIL_PAGE_SIZE, EMPTY_FILTER } from "../../constants/reports";
import { ReportFixture } from "../../test/ReportFixture";
import type { PeriodView } from "../../types/generated/PeriodView";
import type { ReportView } from "../../types/generated/ReportView";
import { ReportPeriodStore } from "../ReportPeriodStore";
import { ReportsStore } from "../ReportsStore";
import { ToastStore } from "../ToastStore";
import { FakeReportsApi } from "./support/FakeReportsApi";

describe("ReportsStore", () => {
  const nov = { start: "2026-11-01", end: "2026-11-30" };
  let api: FakeReportsApi;
  let reports: ReportsStore;
  let toasts: ToastStore;

  beforeEach(() => {
    api = new FakeReportsApi();
    toasts = new ToastStore();
    reports = new ReportsStore(api, new ReportPeriodStore(api, toasts), toasts);
  });

  it("loads with the default query", async () => {
    await reports.load();
    expect(api.getReport).toHaveBeenLastCalledWith({
      period: nov,
      filter: EMPTY_FILTER,
      group_by: "project",
      detail_limit: DETAIL_PAGE_SIZE,
    });
    expect(get(reports.view)?.period.label).toBe("Nov 1 – Nov 30, 2026");
  });

  it("filters reset paging; show more pages by the page size; tabs do not fetch", async () => {
    await reports.load();
    await reports.showMore();
    expect(api.getReport).toHaveBeenLastCalledWith(
      expect.objectContaining({ detail_limit: DETAIL_PAGE_SIZE * 2 }),
    );
    await reports.setFilter({ project_id: 1 });
    expect(api.getReport).toHaveBeenLastCalledWith(
      expect.objectContaining({
        detail_limit: DETAIL_PAGE_SIZE,
        filter: { ...EMPTY_FILTER, project_id: 1 },
      }),
    );
    expect(get(reports.filtersActive)).toBe(true);
    reports.setTab("weekly");
    expect(get(reports.tab)).toBe("weekly");
    expect(api.getReport).toHaveBeenCalledTimes(3);
    await reports.clearFilters();
    expect(get(reports.filtersActive)).toBe(false);
  });

  it("shows the answer to the last request even when an older one resolves later", async () => {
    await reports.load();
    let releaseSlow!: (v: ReportView) => void;
    api.getReport.mockImplementationOnce(() => new Promise((r) => (releaseSlow = r)));
    const slow = reports.setGroupBy("tag");
    api.getReport.mockResolvedValueOnce(ReportFixture.view({ total_hours: "new" }));
    await reports.setGroupBy("day");
    releaseSlow(ReportFixture.view({ total_hours: "old" }));
    await slow;
    expect(get(reports.view)?.total_hours).toBe("new");
    expect(get(reports.view)).toEqual(ReportFixture.view({ total_hours: "new" }));
  });

  it("two quick shifts end two periods back and show the last answer", async () => {
    await reports.load();
    let releaseFirst!: (v: PeriodView) => void;
    api.shiftPeriod.mockImplementationOnce(() => new Promise((r) => (releaseFirst = r)));
    api.shiftPeriod.mockResolvedValueOnce({
      start: "2026-09-01",
      end: "2026-09-30",
      label: "Sep 1 – Sep 30, 2026",
    });
    const first = reports.shift(-1);
    const second = reports.shift(-1);
    await vi.waitFor(() => expect(api.shiftPeriod).toHaveBeenCalledTimes(1));
    releaseFirst({ start: "2026-10-01", end: "2026-10-31", label: "Oct 1 – Oct 31, 2026" });
    await Promise.all([first, second]);
    expect(api.shiftPeriod).toHaveBeenLastCalledWith(
      { start: "2026-10-01", end: "2026-10-31" },
      -1,
    );
    expect(api.getReport).toHaveBeenLastCalledWith(
      expect.objectContaining({ period: { start: "2026-09-01", end: "2026-09-30" } }),
    );
  });

  it("a stale request that fails stays silent; the latest one that fails toasts", async () => {
    await reports.load();
    let failSlow!: (e: unknown) => void;
    api.getReport.mockImplementationOnce(() => new Promise((_, r) => (failSlow = r)));
    const slow = reports.setGroupBy("tag");
    await reports.setGroupBy("day");
    failSlow({ code: "invalid_input", message: "Old failure" });
    await slow;
    expect(get(toasts.current)).toBeNull();
    api.getReport.mockRejectedValueOnce({ code: "invalid_input", message: "New failure" });
    await reports.setGroupBy("tag");
    expect(get(toasts.current)?.text).toBe("New failure");
  });

  it("reload does nothing before the first load", async () => {
    await reports.reload();
    expect(api.getReport).not.toHaveBeenCalled();
  });

  it("exposes its scope for exports", async () => {
    expect(reports.scope()).toBeNull();
    await reports.load();
    await reports.setFilter({ project_id: 1 });
    await reports.setGroupBy("tag");
    expect(reports.scope()).toEqual({
      period: nov,
      filter: { ...EMPTY_FILTER, project_id: 1 },
      group_by: "tag",
    });
  });
});
