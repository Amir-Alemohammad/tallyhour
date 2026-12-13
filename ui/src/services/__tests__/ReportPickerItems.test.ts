import { describe, expect, it } from "vitest";
import { ReportFixture } from "../../test/ReportFixture";
import { ReportPickerItems } from "../ReportPickerItems";

const { options } = ReportFixture.view();

describe("ReportPickerItems", () => {
  it("puts All first with the total and separates the list", () => {
    const items = ReportPickerItems.projects(options);
    expect(items[0]).toMatchObject({ value: null, label: "All projects", meta: "150:45" });
    expect(items[1]).toMatchObject({
      value: 1,
      label: "Platform API",
      color: "#4C8DFF",
      meta: "150:45",
      separator: true,
    });
    expect(ReportPickerItems.tags(options)[0]).toEqual({ value: null, label: "All tags" });
  });

  it("lists tags with their hours and no color when they have none", () => {
    const [, tag] = ReportPickerItems.tags(options);
    expect(tag).toMatchObject({ value: 1, label: "backend", meta: "150:45", separator: true });
    expect(tag.color).toBeUndefined();
  });
});
