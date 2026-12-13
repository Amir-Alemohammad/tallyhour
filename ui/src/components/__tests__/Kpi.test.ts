import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { text } from "../../test/snippets";
import Kpi from "../Kpi.svelte";
import ProgressBar from "../ProgressBar.svelte";

describe("Kpi and ProgressBar", () => {
  it("ProgressBar clamps to 0..100", () => {
    const high = render(ProgressBar, { value: 1.4 });
    expect(high.getByRole("progressbar")).toHaveAttribute("aria-valuenow", "100");
    const low = render(ProgressBar, { value: -2 });
    expect(low.getAllByRole("progressbar")[1]).toHaveAttribute("aria-valuenow", "0");
  });

  it("ProgressBar sets the fill width", () => {
    const { getByRole } = render(ProgressBar, { value: 0.5, tone: "ok" });
    expect(getByRole("progressbar").querySelector("i")).toHaveStyle({ width: "50%" });
  });

  it("ProgressBar color wins over tone", () => {
    const { getByRole } = render(ProgressBar, { value: 0.5, tone: "ok", color: "#4C8DFF" });
    expect(getByRole("progressbar").querySelector("i")).toHaveStyle({ background: "#4C8DFF" });
  });

  it("Kpi shows label, value, unit and children", () => {
    const { getByText } = render(Kpi, {
      label: "Worked",
      value: "150",
      unit: "h",
      children: text("of required"),
    });
    expect(getByText("Worked")).toHaveClass("lbl");
    expect(getByText("150")).toBeInTheDocument();
    expect(getByText("h")).toHaveClass("u");
    expect(getByText("of required")).toBeInTheDocument();
  });
});
