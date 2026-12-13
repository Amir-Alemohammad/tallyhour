import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { ReportFixture } from "../../../test/ReportFixture";
import WeeklyTab from "../WeeklyTab.svelte";

describe("WeeklyTab", () => {
  it("weeks as columns, zero cells muted, grand total in accent", () => {
    const weekly = ReportFixture.view().weekly;
    const { getByRole, getAllByText, container } = render(WeeklyTab, { weekly, column: "Project" });
    expect(getByRole("columnheader", { name: "Project" })).toBeInTheDocument();
    expect(getByRole("columnheader", { name: "Nov 2–8" })).toBeInTheDocument();
    expect(getByRole("columnheader", { name: "Nov 9–15" })).toBeInTheDocument();
    expect(getByRole("columnheader", { name: "Total" })).toBeInTheDocument();
    expect(getAllByText("0:00")[0]).toHaveClass("muted");
    expect(getByRole("rowheader", { name: "Platform API" })).toBeInTheDocument();
    expect(container.querySelector("tbody .row-total")).toHaveTextContent("8:00");
    expect(container.querySelector("tfoot .grand")).toHaveTextContent("8:00");
  });

  it("footer lists the week totals", () => {
    const weekly = ReportFixture.view().weekly;
    const { container } = render(WeeklyTab, { weekly, column: "Tag" });
    const footer = container.querySelector("tfoot tr") as HTMLElement;
    const cells = Array.from(footer.children).map((cell) => cell.textContent?.trim());
    expect(cells).toEqual(["Total", "8:00", "0:00", "8:00"]);
  });
});
