import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../../test/user";
import ReportsHeader from "../ReportsHeader.svelte";

function mount() {
  const handlers = {
    ontab: vi.fn(),
    onshift: vi.fn(),
    onapply: vi.fn(),
    onexport: vi.fn(),
  };
  const view = render(ReportsHeader, {
    tab: "summary",
    label: "Nov 1 – Nov 30, 2026",
    period: { start: "2026-11-01", end: "2026-11-30" },
    preset: "lastMonth",
    presets: [],
    ...handlers,
  });
  return { ...view, ...handlers };
}

describe("ReportsHeader", () => {
  it("tabs, shifting and export", async () => {
    const { getByRole, ontab, onshift, onexport } = mount();
    await user.click(getByRole("button", { name: "Weekly" }));
    expect(ontab).toHaveBeenCalledWith("weekly");
    await user.click(getByRole("button", { name: "Previous period" }));
    expect(onshift).toHaveBeenCalledWith(-1);
    await user.click(getByRole("button", { name: "Next period" }));
    expect(onshift).toHaveBeenCalledWith(1);
    await user.click(getByRole("button", { name: "Export" }));
    expect(onexport).toHaveBeenCalled();
    expect(getByRole("heading", { name: "Reports" })).toBeInTheDocument();
  });

  it("marks the current tab and shows the period label", () => {
    const { getByRole } = mount();
    expect(getByRole("button", { name: "Summary" })).toHaveAttribute("aria-pressed", "true");
    expect(getByRole("button", { name: /Nov 1 – Nov 30, 2026/ })).toBeInTheDocument();
  });
});
