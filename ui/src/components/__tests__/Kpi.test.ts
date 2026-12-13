import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { text } from "../../test/snippets";
import Kpi from "../Kpi.svelte";
import { KpiParts } from "../../services/KpiParts";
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

  it("ProgressBar paints the warn tone", () => {
    const { getByRole } = render(ProgressBar, { value: 0.5, tone: "warn" });
    expect(getByRole("progressbar").querySelector("i")?.getAttribute("style")).toContain(
      "var(--warn)",
    );
  });

  it("Kpi shows label, parts and children", () => {
    const { getByText } = render(Kpi, {
      label: "Worked",
      parts: KpiParts.duration({ sign: "", hours: "150", minutes: "45" }),
      children: text("of required"),
    });
    expect(getByText("Worked")).toHaveClass("lbl");
    expect(getByText("150")).toBeInTheDocument();
    expect(getByText("45")).toBeInTheDocument();
    expect(getByText("h")).toHaveClass("u");
    expect(getByText("of required")).toBeInTheDocument();
  });

  it("Kpi marks currency parts and money tiles", () => {
    const { getByText, container } = render(Kpi, {
      label: "Salary",
      money: true,
      tone: "ok",
      parts: KpiParts.money({ prefix: "", amount: "2,703", suffix: "IRT" }),
    });
    expect(getByText("IRT")).toHaveClass("u", "cur");
    expect(container.querySelector(".kpi")).toHaveClass("money");
  });
});
