import { describe, expect, it } from "vitest";
import { FakeTrackerApi } from "../../stores/__tests__/support/FakeTrackerApi";
import { EntryForm } from "../EntryForm";

describe("EntryForm", () => {
  it("fieldsOf copies the editable fields", () => {
    const entry = FakeTrackerApi.view({
      description: "Spec",
      project_id: 1,
      tag_ids: [2],
      billable: false,
    });
    const fields = EntryForm.fieldsOf(entry);
    expect(fields).toEqual({ description: "Spec", project_id: 1, tag_ids: [2], billable: false });
    expect(fields.tag_ids).not.toBe(entry.tag_ids);
  });
});
