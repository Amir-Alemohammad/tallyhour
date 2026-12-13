import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import Segmented from "../Segmented.svelte";

const OPTIONS = [
  { value: "timer", label: "Timer mode", icon: "clock" as const },
  { value: "manual", label: "Manual entry mode", icon: "list" as const },
];

describe("Segmented", () => {
  it("marks the selected option and reports changes", async () => {
    const onchange = vi.fn();
    const { getByRole } = render(Segmented, {
      ariaLabel: "Entry mode",
      appearance: "icon",
      value: "timer",
      onchange,
      options: OPTIONS,
    });
    expect(getByRole("group", { name: "Entry mode" })).toHaveClass("seg");
    expect(getByRole("button", { name: "Timer mode" })).toHaveAttribute("aria-pressed", "true");
    await user.click(getByRole("button", { name: "Manual entry mode" }));
    expect(onchange).toHaveBeenCalledWith("manual");
  });

  it("text appearance shows the labels", () => {
    const { getByRole } = render(Segmented, {
      ariaLabel: "Mode",
      value: "manual",
      onchange: vi.fn(),
      options: OPTIONS,
    });
    expect(getByRole("button", { name: "Manual entry mode" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(getByRole("button", { name: "Timer mode" })).toHaveAttribute("aria-pressed", "false");
  });
});
