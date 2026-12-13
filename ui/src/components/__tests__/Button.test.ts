import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { text } from "../../test/snippets";
import { user } from "../../test/user";
import Button from "../Button.svelte";
import IconButton from "../IconButton.svelte";

describe("buttons", () => {
  it("primary Button uses .btnp and only fires when enabled", async () => {
    const onclick = vi.fn();
    const { getByRole, rerender } = render(Button, {
      variant: "primary",
      onclick,
      children: text("Add"),
    });
    expect(getByRole("button", { name: "Add" })).toHaveClass("btnp");
    await user.click(getByRole("button"));
    expect(onclick).toHaveBeenCalledOnce();
    await rerender({ disabled: true });
    await user.click(getByRole("button"));
    expect(onclick).toHaveBeenCalledOnce();
  });

  it("stop Button reuses .btnp with the stop colours", () => {
    const { getByRole } = render(Button, { variant: "stop", children: text("Stop") });
    expect(getByRole("button")).toHaveClass("btnp", "stop");
  });

  it("IconButton exposes its label as aria-label and title", () => {
    const { getByRole } = render(IconButton, { label: "Delete entry", icon: "trash" });
    const button = getByRole("button", { name: "Delete entry" });
    expect(button).toHaveAttribute("title", "Delete entry");
    expect(button).toHaveClass("ib");
  });
});
