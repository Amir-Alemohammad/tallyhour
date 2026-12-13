import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import DialogHarness from "./DialogHarness.svelte";

describe("Dialog", () => {
  it("is labelled, closes on Escape and the close button, and focuses the first input", async () => {
    const onclose = vi.fn();
    const { getByRole } = render(DialogHarness, { open: true, title: "Edit time entry", onclose });
    const dialog = getByRole("dialog", { name: "Edit time entry" });
    expect(dialog).toHaveAttribute("aria-modal", "true");
    expect(document.activeElement?.tagName).toBe("INPUT");
    await user.keyboard("{Escape}");
    await user.click(getByRole("button", { name: "Close" }));
    expect(onclose).toHaveBeenCalledTimes(2);
  });

  it("renders nothing when closed and ignores overlay clicks", async () => {
    const onclose = vi.fn();
    const closed = render(DialogHarness, { open: false, title: "Hidden", onclose });
    expect(closed.queryByRole("dialog")).toBeNull();
    closed.unmount();
    const { container } = render(DialogHarness, { open: true, title: "Shown", onclose });
    await user.click(container.ownerDocument.querySelector(".overlay") as HTMLElement);
    expect(onclose).not.toHaveBeenCalled();
  });

  it("Escape in a nested Picker closes only the picker, the second closes the dialog", async () => {
    const onclose = vi.fn();
    const { getByRole, queryByRole } = render(DialogHarness, {
      open: true,
      title: "Edit time entry",
      onclose,
      withPicker: true,
    });
    const trigger = getByRole("button", { name: /Project: Alpha/ });
    await user.click(trigger);
    expect(getByRole("listbox")).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(queryByRole("listbox")).toBeNull();
    expect(onclose).not.toHaveBeenCalled();
    expect(trigger).toHaveFocus();
    await user.keyboard("{Escape}");
    expect(onclose).toHaveBeenCalledOnce();
  });

  it("flush drops the built-in head and padding; Escape still closes", async () => {
    const onclose = vi.fn();
    const { getByRole, queryByRole } = render(DialogHarness, {
      open: true,
      title: "Flush",
      onclose,
      flush: true,
    });
    expect(queryByRole("button", { name: "Close" })).toBeNull();
    expect(getByRole("dialog", { name: "Flush" })).toHaveClass("flush");
    await user.keyboard("{Escape}");
    expect(onclose).toHaveBeenCalledOnce();
  });

  it("ignores Escape and disables Close while closeDisabled", async () => {
    const onclose = vi.fn();
    const { getByRole } = render(DialogHarness, {
      open: true,
      title: "Busy",
      onclose,
      closeDisabled: true,
    });
    await user.keyboard("{Escape}");
    expect(getByRole("button", { name: "Close" })).toBeDisabled();
    expect(onclose).not.toHaveBeenCalled();
  });
});
