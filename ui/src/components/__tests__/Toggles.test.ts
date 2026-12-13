import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import Checkbox from "../Checkbox.svelte";
import Switch from "../Switch.svelte";

describe("toggles", () => {
  it("Switch toggles and reports the new state", async () => {
    const onchange = vi.fn();
    const { getByRole } = render(Switch, { label: "Show in top bar", checked: false, onchange });
    expect(getByRole("switch")).toHaveClass("sw");
    await user.click(getByRole("switch"));
    expect(onchange).toHaveBeenCalledWith(true);
    expect(getByRole("switch")).toHaveAttribute("aria-checked", "true");
  });

  it("Checkbox toggles through its label", async () => {
    const onchange = vi.fn();
    const { getByLabelText } = render(Checkbox, { label: "Billable", checked: false, onchange });
    const box = getByLabelText("Billable");
    expect(box).toHaveClass("cb");
    await user.click(box);
    expect(onchange).toHaveBeenCalledWith(true);
    expect(box).toBeChecked();
    await user.click(box);
    expect(onchange).toHaveBeenLastCalledWith(false);
  });

  it("Checkbox can be disabled", () => {
    const { getByLabelText } = render(Checkbox, { label: "Locked", checked: true, disabled: true });
    expect(getByLabelText("Locked")).toBeDisabled();
  });
});
