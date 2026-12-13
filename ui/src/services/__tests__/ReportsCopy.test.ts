import { describe, expect, it } from "vitest";
import { ReportsCopy } from "../ReportsCopy";

describe("ReportsCopy", () => {
  it("builds the group texts from the grouping", () => {
    expect(ReportsCopy.groupTitle("project")).toBe("By project");
    expect(ReportsCopy.groupTitle("description")).toBe("By description");
    expect(ReportsCopy.groupColumn("project")).toBe("Project");
    expect(ReportsCopy.groupNoun("description")).toBe("description");
  });

  it("carries the values into the notes", () => {
    expect(ReportsCopy.targetNote("6:54")).toBe("dashed line = target 6:54");
    expect(ReportsCopy.editRequired("Nov 2026")).toBe("Edit required hours for Nov 2026");
    expect(ReportsCopy.requiredField("Nov 2026")).toBe("Required hours for Nov 2026");
    expect(ReportsCopy.valueNote("$17.93")).toContain("effective hourly rate ($17.93/h)");
  });
});
