import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { ReportFixture } from "../../../test/ReportFixture";
import { user } from "../../../test/user";
import DetailTab from "../DetailTab.svelte";

describe("DetailTab", () => {
  const handlers = () => ({ onedit: vi.fn(), ondelete: vi.fn(), onmore: vi.fn() });

  it("lists rows with actions and pages", async () => {
    const detail = ReportFixture.view().detail;
    const { onedit, ondelete, onmore } = handlers();
    const { getByRole, getAllByRole, getByText } = render(DetailTab, {
      detail,
      worked: "150:45",
      onedit,
      ondelete,
      onmore,
    });
    expect(getByText("(no description)")).toHaveClass("muted");
    expect(getByText("Rate limiter for public API")).not.toHaveClass("muted");
    await user.click(getAllByRole("button", { name: "Edit entry" })[0]);
    expect(onedit).toHaveBeenCalledWith(detail.rows[0].entry);
    await user.click(getAllByRole("button", { name: "Delete entry" })[1]);
    expect(ondelete).toHaveBeenCalledWith(detail.rows[1].entry);
    await user.click(getByRole("button", { name: "Show 50 more" }));
    expect(onmore).toHaveBeenCalledTimes(1);
    expect(getByText("71 entries")).toBeInTheDocument();
  });

  it("shows the seven columns and the row cells", () => {
    const detail = ReportFixture.view().detail;
    const { getAllByRole, container } = render(DetailTab, {
      detail,
      worked: "150:45",
      ...handlers(),
    });
    const headers = getAllByRole("columnheader").map((cell) => cell.textContent?.trim());
    expect(headers).toEqual([
      "Date",
      "Description",
      "Project",
      "Tags",
      "Time",
      "Duration",
      "Actions",
    ]);
    const first = container.querySelector("tbody tr") as HTMLElement;
    const cells = Array.from(first.children).map((cell) => cell.textContent?.trim());
    expect(cells.slice(0, 6)).toEqual([
      "Nov 2",
      "Rate limiter for public API",
      "Platform API",
      "backend",
      "09:00 – 10:00",
      "1:00",
    ]);
    const footer = container.querySelector("tfoot tr") as HTMLElement;
    const totals = Array.from(footer.children).map((cell) => cell.textContent?.trim());
    expect(totals).toEqual(["71 entries", "", "", "", "Total", "150:45", ""]);
  });

  it("no Show more on the last page", () => {
    const detail = { ...ReportFixture.view().detail, has_more: false };
    const { queryByRole } = render(DetailTab, { detail, worked: "150:45", ...handlers() });
    expect(queryByRole("button", { name: "Show 50 more" })).toBeNull();
  });
});
