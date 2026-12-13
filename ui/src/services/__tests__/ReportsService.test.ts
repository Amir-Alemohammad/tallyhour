import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import type { ReportQuery } from "../../types/generated/ReportQuery";
import { ReportsService } from "../ReportsService";

afterEach(() => clearMocks());

describe("ReportsService", () => {
  it("invokes the report commands with snake_case arguments", async () => {
    const calls = IpcRecorder.start({});
    const s = new ReportsService();
    const query: ReportQuery = {
      period: { start: "2026-11-01", end: "2026-11-30" },
      filter: { project_id: null, tag_id: null, billable: "any" },
      group_by: "project",
      detail_limit: 50,
    };
    await s.getReport(query);
    await s.presets();
    await s.shiftPeriod({ start: "2026-11-01", end: "2026-11-30" }, -1);
    expect(calls).toEqual([
      ["get_report", { query }],
      ["report_presets", {}],
      ["shift_period", { period: { start: "2026-11-01", end: "2026-11-30" }, direction: -1 }],
    ]);
  });
});
