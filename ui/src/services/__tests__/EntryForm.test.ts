import { describe, expect, it } from "vitest";
import { FakeCatalogApi } from "../../stores/__tests__/support/FakeCatalogApi";
import { FakeTrackerApi } from "../../stores/__tests__/support/FakeTrackerApi";
import type { ProjectView } from "../../types/generated/ProjectView";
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

  it("toggleTag adds a missing tag and removes a present one", () => {
    const tags = [1, 2];
    expect(EntryForm.toggleTag(tags, 3)).toEqual([1, 2, 3]);
    expect(EntryForm.toggleTag(tags, 1)).toEqual([2]);
    expect(tags).toEqual([1, 2]);
  });

  it("withProject applies the picked project's billable default", () => {
    const state = EntryForm.blank("2026-12-11", "09:00", "10:00", null, true);
    expect(EntryForm.withProject(state, 5, projects)).toMatchObject({
      projectId: 5,
      billable: false,
    });
    expect(EntryForm.withProject(state, 1, projects)).toMatchObject({
      projectId: 1,
      billable: true,
    });
    const none = EntryForm.withProject({ ...state, billable: false }, null, projects);
    expect(none).toMatchObject({ projectId: null, billable: false });
    expect(state.projectId).toBeNull();
  });

  it("projectItems leads with No project, hides archived unless current, separates projects", () => {
    const items = EntryForm.projectItems(projects, null);
    expect(items.map((i) => i.label)).toEqual(["No project", "Platform API", "Research"]);
    expect(items[0]).toMatchObject({ value: null, muted: true });
    expect(items[1]).toMatchObject({ value: 1, color: "#4C8DFF", separator: true });
    expect(items[2].separator).toBe(false);
    const withArchived = EntryForm.projectItems(projects, 9);
    expect(withArchived.map((i) => i.label)).toContain("Old client");
  });

  it("forSlot prefills the day, the hour and the tracker's project", () => {
    const draft = { description: "x", project_id: 2, tag_ids: [1], billable: true };
    const slotProjects = [FakeCatalogApi.project({ id: 2, billable_default: false })];
    expect(
      EntryForm.forSlot("2026-12-08", { from: "09:00", to: "10:00" }, draft, slotProjects),
    ).toEqual({
      description: "",
      projectId: 2,
      tagIds: [],
      billable: false,
      date: "2026-12-08",
      from: "09:00",
      to: "10:00",
    });
    const noProject = { ...draft, project_id: null };
    expect(
      EntryForm.forSlot("2026-12-08", { from: "19:00", to: "20:00" }, noProject, slotProjects)
        .billable,
    ).toBe(true);
  });

  it("forSlot keeps billable false when there is no project", () => {
    const draft = { description: "", project_id: null, tag_ids: [], billable: false };
    const form = EntryForm.forSlot("2026-12-08", { from: "09:00", to: "10:00" }, draft, []);
    expect(form).toMatchObject({ projectId: null, billable: false });
  });
});

const projects: ProjectView[] = [
  { id: 1, name: "Platform API", color: "#4C8DFF", billable_default: true, archived: false },
  { id: 9, name: "Old client", color: "#E5484D", billable_default: true, archived: true },
  { id: 5, name: "Research", color: "#2BB3A3", billable_default: false, archived: false },
];
