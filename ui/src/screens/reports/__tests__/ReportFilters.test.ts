import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { EMPTY_FILTER } from "../../../constants/reports";
import { ReportFixture } from "../../../test/ReportFixture";
import { user } from "../../../test/user";
import type { ReportFilterInput } from "../../../types/generated/ReportFilterInput";
import ReportFilters from "../ReportFilters.svelte";

const { options } = ReportFixture.view();

function mount(filter: ReportFilterInput = EMPTY_FILTER, active = false) {
  const handlers = { onfilter: vi.fn(), ongroup: vi.fn(), onclear: vi.fn() };
  const view = render(ReportFilters, { options, filter, groupBy: "project", active, ...handlers });
  return { ...view, ...handlers };
}

describe("ReportFilters", () => {
  it("shows hours per option and sends the picked filter", async () => {
    const { getByRole, queryByRole, onfilter } = mount();
    await user.click(getByRole("button", { name: "Filter by project: All projects" }));
    expect(getByRole("option", { name: /Platform API.*150:45/ })).toBeInTheDocument();
    await user.click(getByRole("option", { name: /Platform API/ }));
    expect(onfilter).toHaveBeenCalledWith({ project_id: 1 });
    await user.click(getByRole("button", { name: "Filter by billable: Any billing" }));
    await user.click(getByRole("option", { name: "Billable only" }));
    expect(onfilter).toHaveBeenLastCalledWith({ billable: "yes" });
    expect(queryByRole("button", { name: "Clear filters" })).toBeNull();
  });

  it("sends a tag filter", async () => {
    const { getByRole, onfilter } = mount();
    await user.click(getByRole("button", { name: "Filter by tag: All tags" }));
    await user.click(getByRole("option", { name: /backend/ }));
    expect(onfilter).toHaveBeenCalledWith({ tag_id: 1 });
  });

  it("an active filter stays named and highlighted, and can be cleared", async () => {
    const { getByRole, onclear } = mount({ ...EMPTY_FILTER, project_id: 1 }, true);
    expect(getByRole("button", { name: "Filter by project: Platform API" })).toHaveClass("active");
    await user.click(getByRole("button", { name: "Clear filters" }));
    expect(onclear).toHaveBeenCalled();
  });

  it("group by", async () => {
    const { getByRole, ongroup } = mount();
    await user.click(getByRole("button", { name: "Group by: Group by Project" }));
    await user.click(getByRole("option", { name: "Description" }));
    expect(ongroup).toHaveBeenCalledWith("description");
  });
});
