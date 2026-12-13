import { describe, expect, it } from "vitest";
import { ExportCopy } from "../ExportCopy";

describe("ExportCopy", () => {
  it("names the groups option after the grouping and the download after the format", () => {
    expect(ExportCopy.optionLabel("groups", "tag")).toBe("Hours by tag");
    expect(ExportCopy.optionLabel("signature", "tag")).toBe("Signature lines (PDF)");
    expect(ExportCopy.downloadLabel("xlsx")).toBe("Download Excel");
  });
});
