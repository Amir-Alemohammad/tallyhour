import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import Picker from "../Picker.svelte";

const ITEMS = [
  { value: "", label: "No project", muted: true },
  { value: "1", label: "Platform API", color: "#4C8DFF", separator: true, meta: "40:00" },
  { value: "2", label: "Dashboard UI", color: "#F28C38" },
];

describe("Picker", () => {
  it("opens, marks the selection, picks and closes", async () => {
    const onpick = vi.fn();
    const { getByRole, queryByRole } = render(Picker, {
      items: ITEMS,
      value: "1",
      onpick,
      ariaLabel: "Project",
    });
    await user.click(getByRole("button", { name: /Platform API/ }));
    expect(getByRole("option", { name: /Platform API/ })).toHaveAttribute("aria-selected", "true");
    await user.click(getByRole("option", { name: /Dashboard UI/ }));
    expect(onpick).toHaveBeenCalledWith("2");
    expect(queryByRole("listbox")).toBeNull();
  });

  it("closes on Escape and shows search only above six items", async () => {
    const { getByRole, queryByRole, queryByPlaceholderText } = render(Picker, {
      items: ITEMS,
      value: "",
      onpick: vi.fn(),
      ariaLabel: "Project",
    });
    await user.click(getByRole("button"));
    expect(queryByPlaceholderText("Search…")).toBeNull();
    expect(getByRole("listbox")).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(queryByRole("listbox")).toBeNull();
  });

  it("does not let Escape reach an enclosing handler", async () => {
    const outer = vi.fn();
    document.addEventListener("keydown", outer);
    const { getByRole } = render(Picker, {
      items: ITEMS,
      value: "",
      onpick: vi.fn(),
      ariaLabel: "Project",
    });
    await user.click(getByRole("button"));
    await user.keyboard("{Escape}");
    document.removeEventListener("keydown", outer);
    expect(outer).not.toHaveBeenCalled();
  });

  it("returns focus to the trigger after Escape and after a pick", async () => {
    const { getByRole } = render(Picker, {
      items: ITEMS,
      value: "",
      onpick: vi.fn(),
      ariaLabel: "Project",
    });
    const trigger = getByRole("button");
    await user.click(trigger);
    expect(trigger).not.toHaveFocus();
    await user.keyboard("{Escape}");
    expect(trigger).toHaveFocus();
    await user.click(trigger);
    await user.click(getByRole("option", { name: /Dashboard UI/ }));
    expect(trigger).toHaveFocus();
  });

  it("focuses the search box on open", async () => {
    const items = Array.from({ length: 7 }, (_, i) => ({ value: String(i), label: `Item ${i}` }));
    const { getByRole, getByPlaceholderText } = render(Picker, {
      items,
      value: "0",
      onpick: vi.fn(),
      ariaLabel: "P",
    });
    await user.click(getByRole("button"));
    expect(getByPlaceholderText("Search…")).toHaveFocus();
  });

  it("closes when the scrim is clicked", async () => {
    const { getByRole, queryByRole, container } = render(Picker, {
      items: ITEMS,
      value: "",
      onpick: vi.fn(),
      ariaLabel: "Project",
    });
    await user.click(getByRole("button"));
    await user.click(container.ownerDocument.querySelector(".scrim") as HTMLElement);
    expect(queryByRole("listbox")).toBeNull();
  });

  it("filters with the search box and shows No matches", async () => {
    const items = Array.from({ length: 7 }, (_, i) => ({ value: String(i), label: `Item ${i}` }));
    const { getByRole, getByPlaceholderText, getByText, queryAllByRole } = render(Picker, {
      items,
      value: "0",
      onpick: vi.fn(),
      ariaLabel: "Project",
    });
    await user.click(getByRole("button"));
    await user.type(getByPlaceholderText("Search…"), "item 3");
    expect(queryAllByRole("option")).toHaveLength(1);
    await user.clear(getByPlaceholderText("Search…"));
    await user.type(getByPlaceholderText("Search…"), "zzz");
    expect(getByText("No matches")).toBeInTheDocument();
  });

  it("highlights a non-neutral value", () => {
    const { getByRole } = render(Picker, {
      items: ITEMS,
      value: "1",
      neutral: "",
      onpick: vi.fn(),
      ariaLabel: "Filter",
    });
    expect(getByRole("button")).toHaveClass("active");
  });

  it("draws an optional icon before the label", () => {
    const { container } = render(Picker, {
      items: ITEMS,
      value: "1",
      onpick: vi.fn(),
      ariaLabel: "Project",
      icon: "folder",
    });
    expect(container.querySelector(".btn .ico svg")).not.toBeNull();
  });
});
