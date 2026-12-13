import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import TimeField from "../TimeField.svelte";

describe("TimeField", () => {
  it("normalizes on blur and reports the change", async () => {
    const onchange = vi.fn();
    const { getByRole } = render(TimeField, { value: "", ariaLabel: "From", onchange });
    await user.type(getByRole("textbox", { name: "From" }), "930");
    await user.tab();
    expect(getByRole("textbox", { name: "From" })).toHaveValue("09:30");
    expect(onchange).toHaveBeenCalledWith("09:30");
  });

  it("has the numeric keypad hints", () => {
    const { getByRole } = render(TimeField, { value: "", ariaLabel: "To" });
    const input = getByRole("textbox", { name: "To" });
    expect(input).toHaveAttribute("inputmode", "numeric");
    expect(input).toHaveAttribute("maxlength", "5");
    expect(input).toHaveAttribute("placeholder", "09:00");
  });
});
