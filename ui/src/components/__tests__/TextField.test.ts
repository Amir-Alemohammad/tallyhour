import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import TextField from "../TextField.svelte";

describe("TextField", () => {
  it("commits on change and shows the error", async () => {
    const onchange = vi.fn();
    const { getByLabelText, getByRole } = render(TextField, {
      id: "amt",
      label: "Amount",
      value: "1",
      error: "Use at most 4 decimal places",
      onchange,
    });
    const input = getByLabelText("Amount");
    expect(input).toHaveAttribute("aria-invalid", "true");
    expect(input).toHaveAttribute("aria-describedby", "amt-error");
    expect(getByRole("alert")).toHaveTextContent("Use at most 4 decimal places");
    await user.clear(input);
    await user.type(input, "2600");
    expect(onchange).not.toHaveBeenCalled();
    await user.tab();
    expect(onchange).toHaveBeenCalledTimes(1);
    expect(onchange).toHaveBeenCalledWith("2600");
  });

  it("uses aria-label when the label is hidden and has no error", () => {
    const { getByLabelText, queryByRole } = render(TextField, {
      id: "n",
      label: "Name",
      value: "x",
      labelHidden: true,
      onchange: vi.fn(),
    });
    expect(getByLabelText("Name")).toHaveAttribute("aria-invalid", "false");
    expect(queryByRole("alert")).toBeNull();
  });

  it("takes a new value from the parent only while unfocused", async () => {
    const { getByLabelText, rerender } = render(TextField, {
      id: "n",
      label: "Name",
      value: "a",
      onchange: vi.fn(),
    });
    const input = getByLabelText("Name") as HTMLInputElement;
    await rerender({ value: "b" });
    expect(input.value).toBe("b");
    await user.click(input);
    await user.type(input, "z");
    await rerender({ value: "c" });
    expect(input.value).toBe("bz");
  });

  it("shows a value the parent changed while focused once the input blurs", async () => {
    const { getByLabelText, rerender } = render(TextField, {
      id: "n",
      label: "Name",
      value: "2600",
      onchange: vi.fn(),
    });
    const input = getByLabelText("Name") as HTMLInputElement;
    await user.click(input);
    await rerender({ value: "2600.5" });
    expect(input.value).toBe("2600");
    await user.tab();
    expect(input.value).toBe("2600.5");
  });
});
