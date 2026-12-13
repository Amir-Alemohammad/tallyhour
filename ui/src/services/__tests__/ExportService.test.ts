import { clearMocks } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { DEFAULT_EXPORT_OPTIONS } from "../../constants/export";
import { EMPTY_FILTER } from "../../constants/reports";
import { IpcRecorder } from "../../test/IpcRecorder";
import type { ExportRequest } from "../../types/generated/ExportRequest";
import { ExportService } from "../ExportService";

afterEach(() => clearMocks());

describe("ExportService", () => {
  it("invokes the export commands with the request", async () => {
    const calls = IpcRecorder.start(null);
    const s = new ExportService();
    const request: ExportRequest = {
      period: { start: "2026-11-01", end: "2026-11-30" },
      filter: EMPTY_FILTER,
      group_by: "project",
      format: "pdf",
      kind: "salary",
      options: DEFAULT_EXPORT_OPTIONS,
    };
    await s.preview(request);
    await s.save(request);
    expect(calls).toEqual([
      ["export_preview", { request }],
      ["export_file", { request }],
    ]);
  });
});
