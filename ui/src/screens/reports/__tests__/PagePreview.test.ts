import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { ExportFixture } from "../../../test/ExportFixture";
import PagePreview from "../PagePreview.svelte";

describe("PagePreview", () => {
  it("draws tables with widths, alignment, strong rows and the entry note", () => {
    const page = {
      ...ExportFixture.page(),
      tables: [
        {
          title: null,
          header: true,
          columns: [
            { header: "Date", right: false, width: 18 },
            { header: "Duration", right: true, width: 14 },
          ],
          rows: [
            ExportFixture.row(["Nov 2", "8:00"]),
            ExportFixture.row(["Total", "8:00"], { strong: true }),
          ],
          note: "… and 3 more entries",
          chart: null,
        },
      ],
    };
    const { container, getByRole, getAllByRole, getByText } = render(PagePreview, { page });
    const widths = [...container.querySelectorAll("col")].map((col) => col.style.width);
    expect(widths).toEqual(["18%", "14%"]);
    expect(getByRole("columnheader", { name: "Duration" })).toHaveClass("right");
    expect(getByRole("columnheader", { name: "Date" })).not.toHaveClass("right");
    expect(getAllByRole("cell", { name: "8:00" })[0]).toHaveClass("right");
    expect(getByRole("cell", { name: "Total" }).closest("tr")).toHaveClass("strong");
    expect(getByText("… and 3 more entries")).toBeInTheDocument();
  });

  it("styles the due row, extra and missing cells, and captions", () => {
    const page = {
      ...ExportFixture.page(),
      tables: [
        {
          title: "Hours",
          header: false,
          columns: [
            { header: "Item", right: false, width: 70 },
            { header: "Value", right: true, width: 30 },
          ],
          rows: [
            ExportFixture.row(["Extra hours", "+5:45"], { tones: ["plain", "extra"] }),
            ExportFixture.row(["Missing hours", "-1:00"], { tones: ["plain", "missing"] }),
            ExportFixture.row(["Salary due", "$10"], { due: true }),
          ],
          note: null,
          chart: null,
        },
      ],
    };
    const { getByText, getByRole } = render(PagePreview, { page });
    expect(getByText("Hours")).toHaveClass("caption");
    expect(getByRole("cell", { name: "+5:45" })).toHaveClass("extra");
    expect(getByRole("cell", { name: "-1:00" })).toHaveClass("missing");
    expect(getByRole("cell", { name: "Extra hours" })).not.toHaveClass("extra");
    expect(getByRole("cell", { name: "Salary due" }).closest("tr")).toHaveClass("due");
    expect(getByRole("cell", { name: "-1:00" }).closest("tr")).not.toHaveClass("due");
  });

  it("shows the header, filters, signature and footer; leaves out what is empty", () => {
    const page = { ...ExportFixture.page(), filters: "Filters: Project: Alpha" };
    const { getByText, queryByText, rerender } = render(PagePreview, { page });
    expect(getByText("Salary statement")).toBeInTheDocument();
    expect(getByText("Alex Doe")).toBeInTheDocument();
    expect(getByText("Filters: Project: Alpha")).toBeInTheDocument();
    expect(getByText("Manager approval")).toBeInTheDocument();
    expect(getByText(/Made with Tallyhour/)).toBeInTheDocument();
    rerender({ page: { ...page, filters: null, signature: [] } });
    expect(queryByText("Filters: Project: Alpha")).toBeNull();
    expect(queryByText("Manager approval")).toBeNull();
  });

  it("keeps column widths on a table without a header row", () => {
    const { container, queryAllByRole } = render(PagePreview, { page: ExportFixture.page() });
    const first = container.querySelector("table") as HTMLTableElement;
    expect([...first.querySelectorAll("col")].map((col) => col.style.width)).toEqual([
      "70%",
      "30%",
    ]);
    expect(first.querySelector("thead")).toBeNull();
    expect(queryAllByRole("columnheader").length).toBe(3);
  });

  it("draws a table that has a chart as bars with the total line and no rows", () => {
    const page = { ...ExportFixture.page(), tables: [ExportFixture.weekChartTable()] };
    const { container, getByText, queryByRole } = render(PagePreview, { page });
    const bars = [...container.querySelectorAll<HTMLElement>(".week-bar")];
    expect(bars.map((bar) => bar.style.height)).toEqual(["0%", "100%", "50%"]);
    for (const text of ["Hours by week", "Nov 9–15", "Total", "40h 45m"]) {
      expect(getByText(text)).toBeInTheDocument();
    }
    const total = getByText("Total").closest(".total") as HTMLElement;
    expect(total).toHaveTextContent(/^Total\s*40h 45m$/);
    const slots = [...container.querySelectorAll<HTMLElement>(".slot")];
    const labels = [...container.querySelectorAll<HTMLElement>(".week")];
    expect(slots.map((slot) => slot.textContent?.trim())).toEqual(["0h00m", "27h10m", "13h35m"]);
    expect(labels.map((label) => label.textContent?.replace(/\s+/g, ""))).toEqual([
      "Nov2–8",
      "Nov9–15",
      "Nov16–22",
    ]);
    expect(container.querySelector("table")).toBeNull();
    expect(queryByRole("cell")).toBeNull();
  });

  it("draws each bar's value as its hours and its minutes, so it can wrap between them", () => {
    const page = { ...ExportFixture.page(), tables: [ExportFixture.weekChartTable()] };
    const { container } = render(PagePreview, { page });
    const values = [...container.querySelectorAll<HTMLElement>(".value")];
    expect(
      values.map((value) => [...value.querySelectorAll(".part")].map((part) => part.textContent)),
    ).toEqual([
      ["0h", "00m"],
      ["27h", "10m"],
      ["13h", "35m"],
    ]);
  });
});
