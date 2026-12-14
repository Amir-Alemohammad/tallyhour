import type { ImportDone } from "../types/generated/ImportDone";
import type { ImportPreview } from "../types/generated/ImportPreview";
import type { RestoreDone } from "../types/generated/RestoreDone";
import type { RestorePreview } from "../types/generated/RestorePreview";

/** The import and restore previews of the Rust tests, shared by the data UI tests. */
export class DataFixture {
  static importPreview(patch: Partial<ImportPreview> = {}): ImportPreview {
    return {
      file_name: "report.csv",
      date_order: "month_first",
      order_sample: null,
      figures: [
        { label: "Format", value: "MM/DD/YYYY · 12-hour" },
        { label: "Rows in the file", value: "3" },
        { label: "Dates", value: "Nov 3 – Nov 13, 2026" },
        { label: "New entries", value: "2" },
        { label: "Already in Tallyhour", value: "0" },
        { label: "Skipped", value: "1" },
        { label: "New projects", value: "1" },
        { label: "New tags", value: "2" },
      ],
      new_projects: ["Platform API"],
      new_tags: ["backend", "api"],
      skipped_lines: ["Line 5: the end is not after the start"],
      skipped_more: 0,
      import_label: "Import 2 entries",
      zone_label: "Asia/Tehran (UTC+03:30)",
      can_import: true,
      ...patch,
    };
  }

  /** A file whose dates could be day first or month first: no figures yet. */
  static askingPreview(): ImportPreview {
    return DataFixture.importPreview({
      date_order: null,
      order_sample: "03/04/2026",
      figures: [],
      new_projects: [],
      new_tags: [],
      skipped_lines: [],
      import_label: "Import",
      zone_label: "Asia/Tehran (UTC+03:30)",
      can_import: false,
    });
  }

  static importDone(): ImportDone {
    return {
      entries: 2,
      message: "Imported 2 entries from Clockify · 1 new project · 2 new tags",
    };
  }

  static restorePreview(patch: Partial<RestorePreview> = {}): RestorePreview {
    return {
      file_name: "backup.json",
      figures: [
        { label: "Backup made", value: "Dec 13, 2026 10:15" },
        { label: "Entries", value: "2" },
        { label: "Projects", value: "2" },
        { label: "Tags", value: "2" },
        { label: "Months with different hours", value: "1" },
        { label: "Dates", value: "Nov 2 – Dec 13, 2026" },
        { label: "Running timer", value: "Yes" },
      ],
      warning:
        "Restoring replaces all data in Tallyhour, including 2 entries now. The current database is copied next to it first.",
      ...patch,
    };
  }

  static restoreDone(): RestoreDone {
    return {
      safety_copy: "tallyhour-before-restore-2026-12-13_101500.db",
      message:
        "Backup restored. The old data was saved as tallyhour-before-restore-2026-12-13_101500.db",
    };
  }
}
