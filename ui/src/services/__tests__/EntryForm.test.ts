import { describe, expect, it } from "vitest";
import { FakeTrackerApi } from "../../stores/__tests__/support/FakeTrackerApi";
import { EntryForm } from "../EntryForm";

const view = FakeTrackerApi.view;

describe("EntryForm", () => {
  it("fieldsOf copies the editable fields", () => {
    const entry = view({ description: "Spec", project_id: 1, tag_ids: [2], billable: false });
    const fields = EntryForm.fieldsOf(entry);
    expect(fields).toEqual({ description: "Spec", project_id: 1, tag_ids: [2], billable: false });
    expect(fields.tag_ids).not.toBe(entry.tag_ids);
  });

  it("detects span changes and maps fields", () => {
    const e = view({
      id: 3,
      description: "Spec",
      project_id: 1,
      tag_ids: [2],
      billable: true,
      date: "2026-12-11",
      from: "09:00",
      to: "11:00",
    });
    const s = EntryForm.fromEntry(e);
    expect(EntryForm.spanChanged(s, e)).toBe(false);
    expect(EntryForm.spanChanged({ ...s, to: "11:30" }, e)).toBe(true);
    expect(EntryForm.spanChanged({ ...s, date: "2026-12-10" }, e)).toBe(true);
    expect(EntryForm.fields(s)).toEqual({
      description: "Spec",
      project_id: 1,
      tag_ids: [2],
      billable: true,
    });
    expect(EntryForm.span(s)).toEqual({ date: "2026-12-11", from: "09:00", to: "11:00" });
    expect(EntryForm.spanChanged(s, null)).toBe(true);
  });

  it("blank starts an empty Add time form", () => {
    expect(EntryForm.blank("2026-12-11", "09:00", "10:00", 4, false)).toEqual({
      description: "",
      projectId: 4,
      tagIds: [],
      billable: false,
      date: "2026-12-11",
      from: "09:00",
      to: "10:00",
    });
  });
});
