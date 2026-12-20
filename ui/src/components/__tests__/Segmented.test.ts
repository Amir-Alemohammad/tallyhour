import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { ORDER_OPTIONS } from "../../constants/data";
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

  it("icon appearance gives each option a tooltip, text appearance none", () => {
    const icons = render(Segmented, {
      ariaLabel: "Entry mode",
      appearance: "icon",
      value: "timer",
      onchange: vi.fn(),
      options: OPTIONS,
    });
    expect(icons.getByRole("button", { name: "Timer mode" })).toHaveAttribute(
      "title",
      "Timer mode",
    );
    icons.unmount();
    const text = render(Segmented, {
      ariaLabel: "Mode",
      value: "timer",
      onchange: vi.fn(),
      options: OPTIONS,
    });
    expect(text.getByRole("button", { name: "Timer mode" })).not.toHaveAttribute("title");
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

  it("shows no choice for a null value", () => {
    const { getAllByRole } = render(Segmented, {
      options: ORDER_OPTIONS,
      value: null,
      onchange: vi.fn(),
      ariaLabel: "Order",
    });
    expect(getAllByRole("button").every((b) => b.getAttribute("aria-pressed") === "false")).toBe(
      true,
    );
  });
});
