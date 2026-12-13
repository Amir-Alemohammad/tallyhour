import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import MonthPicker from "../MonthPicker.svelte";

describe("MonthPicker", () => {
  it("steps years and picks a month", async () => {
    const onpick = vi.fn();
    const { getByRole } = render(MonthPicker, { value: "2026-11", onpick, ariaLabel: "Month" });
    expect(getByRole("button", { name: "Month" })).toHaveTextContent("Nov 2026");
    await user.click(getByRole("button", { name: "Month" }));
    expect(getByRole("button", { name: "Nov" })).toHaveAttribute("aria-pressed", "true");
    await user.click(getByRole("button", { name: "Next year" }));
    expect(getByRole("button", { name: "Nov" })).toHaveAttribute("aria-pressed", "false");
    await user.click(getByRole("button", { name: "Feb" }));
    expect(onpick).toHaveBeenCalledWith("2027-02");
  });

  it("steps back a year", async () => {
    const onpick = vi.fn();
    const { getByRole } = render(MonthPicker, { value: "2026-11", onpick, ariaLabel: "Month" });
    await user.click(getByRole("button", { name: "Month" }));
    await user.click(getByRole("button", { name: "Previous year" }));
    await user.click(getByRole("button", { name: "Jan" }));
    expect(onpick).toHaveBeenCalledWith("2025-01");
  });
});
