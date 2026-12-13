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
            { cells: ["Nov 2", "8:00"], strong: false },
            { cells: ["Total", "8:00"], strong: true },
          ],
          note: "… and 3 more entries",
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
});
