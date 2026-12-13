import { vi } from "vitest";
import { ReportFixture } from "../../../test/ReportFixture";
import type { ReportsApi } from "../../../types/api";
import type { PresetKind } from "../../../types/generated/PresetKind";
import type { PresetView } from "../../../types/generated/PresetView";

export class FakeReportsApi implements ReportsApi {
  getReport = vi.fn<ReportsApi["getReport"]>().mockResolvedValue(ReportFixture.view());
  presets = vi.fn<ReportsApi["presets"]>().mockResolvedValue(FakeReportsApi.presetViews());
  shiftPeriod = vi.fn<ReportsApi["shiftPeriod"]>().mockResolvedValue({
    start: "2026-10-01",
    end: "2026-10-31",
    label: "Oct 1 – Oct 31, 2026",
  });

  static presetViews(): PresetView[] {
    const kinds: PresetKind[] = [
      "today",
      "yesterday",
      "thisWeek",
      "lastWeek",
      "thisMonth",
      "lastMonth",
      "last30Days",
      "thisYear",
      "lastYear",
    ];
    return kinds.map((kind) => ({
      kind,
      label: kind,
      period:
        kind === "lastMonth"
          ? { start: "2026-11-01", end: "2026-11-30", label: "Nov 1 – Nov 30, 2026" }
          : { start: "2026-12-13", end: "2026-12-13", label: "Dec 13, 2026" },
    }));
  }
}
