import { render } from "@testing-library/svelte";
import { afterEach, describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import DatePicker from "../DatePicker.svelte";

describe("DatePicker", () => {
  afterEach(() => vi.useRealTimers());

  it("picks a day, Today, Yesterday and pages months", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.setSystemTime(new Date(2026, 11, 13, 12));
    const onpick = vi.fn();
    const { getByRole, getByText } = render(DatePicker, {
      value: "2026-12-11",
      onpick,
      ariaLabel: "Date",
    });
    await user.click(getByRole("button", { name: "Date" }));
    expect(getByText("December 2026")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Wed, Dec 9" }));
    expect(onpick).toHaveBeenLastCalledWith("2026-12-09");
    await user.click(getByRole("button", { name: "Date" }));
    await user.click(getByRole("button", { name: "Yesterday" }));
    expect(onpick).toHaveBeenLastCalledWith("2026-12-12");
    await user.click(getByRole("button", { name: "Date" }));
    await user.click(getByRole("button", { name: "Next month" }));
    expect(getByText("January 2027")).toBeInTheDocument();
  });

  it("marks the selected day and shows a fallback label for bad values", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.setSystemTime(new Date(2026, 11, 13, 12));
    const { getByRole, unmount } = render(DatePicker, {
      value: "2026-12-11",
      onpick: vi.fn(),
      ariaLabel: "Date",
    });
    await user.click(getByRole("button", { name: "Date" }));
    expect(getByRole("button", { name: "Fri, Dec 11" })).toHaveAttribute("aria-pressed", "true");
    unmount();
    const bad = render(DatePicker, { value: "", onpick: vi.fn(), ariaLabel: "Date" });
    expect(bad.getByText("Pick a date")).toBeInTheDocument();
  });

  it("picks Today and pages back a month", async () => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.setSystemTime(new Date(2026, 11, 13, 12));
    const onpick = vi.fn();
    const { getByRole, getByText } = render(DatePicker, {
      value: "2026-12-11",
      onpick,
      ariaLabel: "Date",
    });
    await user.click(getByRole("button", { name: "Date" }));
    await user.click(getByRole("button", { name: "Previous month" }));
    expect(getByText("November 2026")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Today" }));
    expect(onpick).toHaveBeenLastCalledWith("2026-12-13");
  });

  it("closes on Escape", async () => {
    const { getByRole, queryByRole } = render(DatePicker, {
      value: "2026-12-11",
      onpick: vi.fn(),
      ariaLabel: "Date",
    });
    await user.click(getByRole("button", { name: "Date" }));
    expect(getByRole("dialog", { name: "Choose a date" })).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(queryByRole("dialog")).toBeNull();
  });
});
