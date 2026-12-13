import { vi } from "vitest";
import { ExportFixture } from "../../../test/ExportFixture";
import type { ExportApi } from "../../../types/api";

export class FakeExportApi implements ExportApi {
  preview = vi.fn<ExportApi["preview"]>().mockResolvedValue(ExportFixture.preview());
  save = vi.fn<ExportApi["save"]>().mockResolvedValue({
    file_name: "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf",
    path: "/home/u/tallyhour-salary-statement-2026-11-01_2026-11-30.pdf",
  });
}
