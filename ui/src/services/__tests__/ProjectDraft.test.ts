import { describe, expect, it } from "vitest";
import { FakeProjectsApi } from "../../stores/__tests__/support/FakeProjectsApi";
import { ProjectDraft } from "../ProjectDraft";

describe("ProjectDraft", () => {
  it("blank, fromRow and input", () => {
    const row = FakeProjectsApi.row();
    expect(ProjectDraft.blank("#2BB3A3")).toEqual({
      id: null,
      name: "",
      color: "#2BB3A3",
      billable_default: true,
      estimate: "0",
    });
    expect(ProjectDraft.fromRow({ ...row, estimate_hours: null }).estimate).toBe("0");
    expect(ProjectDraft.fromRow(row)).toEqual({
      id: 1,
      name: "Platform API",
      color: "#4C8DFF",
      billable_default: true,
      estimate: "400",
    });
    expect(
      ProjectDraft.input({
        id: 3,
        name: "Ops",
        color: "#2BB3A3",
        billable_default: false,
        estimate: "40",
      }),
    ).toEqual({ name: "Ops", color: "#2BB3A3", billable_default: false, estimate_hours: "40" });
  });
});
