import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import IconButton from "../IconButton.svelte";

describe("IconButton", () => {
  it("shows its label as the tooltip", () => {
    const { getByRole } = render(IconButton, { label: "Edit entry", icon: "edit" });
    expect(getByRole("button", { name: "Edit entry" })).toHaveAttribute("title", "Edit entry");
  });

  it("marks a destructive tone for the red hover state", () => {
    const { getByRole } = render(IconButton, {
      label: "Delete entry",
      icon: "trash",
      tone: "destructive",
    });
    expect(getByRole("button", { name: "Delete entry" })).toHaveClass("destructive");
  });
});
