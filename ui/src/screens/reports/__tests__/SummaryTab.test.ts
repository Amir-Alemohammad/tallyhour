import { render, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { ReportFixture } from "../../../test/ReportFixture";
import SummaryTab from "../SummaryTab.svelte";

describe("SummaryTab", () => {
  it("draws the chart from Rust's numbers", () => {
    const view = ReportFixture.view();
    const { getByRole, getByText } = render(SummaryTab, { view, groupBy: "project" });
    expect(getByText("Hours per day")).toBeInTheDocument();
    expect(getByText("dashed line = target 6:54")).toBeInTheDocument();
    const chart = getByRole("img", { name: /Hours per day/ });
    expect(chart.querySelectorAll(".bar-col")).toHaveLength(30);
    const bar = chart.querySelector<HTMLElement>('[title="Nov 2: 8:00"]')!;
    expect(bar.style.height).toBe("92.3%");
    expect(bar).toHaveClass("ok");
    expect(chart.querySelector<HTMLElement>(".target")!.style.bottom).toBe("79.6%");
    expect(getByText("Nov 29")).toBeInTheDocument();
  });

  it("shows the top six in the split list and every group in the table", () => {
    const groups = Array.from({ length: 7 }, (_, i) => ({
      ...ReportFixture.view().groups[0],
      key: String(i),
      name: `G${i}`,
    }));
    const view = ReportFixture.view({ groups });
    const { getAllByText, getByText, getByRole } = render(SummaryTab, { view, groupBy: "tag" });
    expect(getAllByText("G6")).toHaveLength(1);
    expect(getAllByText("G0")).toHaveLength(2);
    expect(getByText("By tag")).toBeInTheDocument();
    expect(getByRole("columnheader", { name: "Tag" })).toBeInTheDocument();
  });

  it("totals and the value footnote", () => {
    const view = ReportFixture.view();
    const { getByText, container } = render(SummaryTab, { view, groupBy: "project" });
    const footer = container.querySelector("tfoot tr") as HTMLElement;
    const cells = Array.from(footer.children).map((cell) => cell.textContent?.trim());
    expect(cells).toEqual(["Total", "", "150:45", "100%", "$2,703.10"]);
    expect(
      getByText(
        "Value = hours × effective hourly rate ($17.93/h). Salary also counts overtime at the overtime rate, from Settings › Pay.",
      ),
    ).toBeInTheDocument();
    const row = within(container.querySelector("tbody tr") as HTMLElement);
    expect(row.getByText("27 entries")).toBeInTheDocument();
    expect(row.getByText("$2,703.10")).toBeInTheDocument();
  });
});
