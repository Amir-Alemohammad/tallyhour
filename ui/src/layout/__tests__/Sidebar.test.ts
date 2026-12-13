import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import Sidebar from "../Sidebar.svelte";

describe("Sidebar", () => {
  it("lists the five screens, marks the active one and shows the running pill", async () => {
    const onnavigate = vi.fn();
    const { getAllByRole, getByRole, getByText, queryByText } = render(Sidebar, {
      screen: "tracker",
      onnavigate,
      runningStartMs: 0,
      now: 5_045_000,
      themeLabel: "Light theme",
      ontoggletheme: vi.fn(),
    });
    expect(getAllByRole("button").map((b) => b.textContent?.trim())).toEqual([
      "Time tracker1:24:05",
      "Calendar",
      "Reports",
      "Projects",
      "Settings",
      "Light theme",
    ]);
    expect(getByRole("button", { name: /Time tracker/ })).toHaveAttribute("aria-current", "page");
    await user.click(getByRole("button", { name: "Reports" }));
    expect(onnavigate).toHaveBeenCalledWith("reports");
    expect(getByText("1:24:05")).toBeInTheDocument();
    expect(queryByText(/This month/)).toBeNull();
  });

  it("hides the pill when nothing runs and toggles the theme", async () => {
    const ontoggletheme = vi.fn();
    const { getByRole, queryByText } = render(Sidebar, {
      screen: "calendar",
      onnavigate: vi.fn(),
      runningStartMs: null,
      now: 5_045_000,
      themeLabel: "Dark theme",
      ontoggletheme,
    });
    expect(queryByText(/\d:\d\d:\d\d/)).toBeNull();
    expect(getByRole("button", { name: "Calendar" })).toHaveAttribute("aria-current", "page");
    await user.click(getByRole("button", { name: "Dark theme" }));
    expect(ontoggletheme).toHaveBeenCalledOnce();
  });
});
