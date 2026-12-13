import { render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { user } from "../../test/user";
import type { PeriodInput } from "../../types/generated/PeriodInput";
import type { PresetView } from "../../types/generated/PresetView";
import RangePicker from "../RangePicker.svelte";

const nov: PeriodInput = { start: "2026-11-01", end: "2026-11-30" };
const lastWeek: PresetView = {
  kind: "lastWeek",
  label: "Last week",
  period: { start: "2026-12-07", end: "2026-12-13", label: "Dec 7 – Dec 13" },
};
const lastMonth: PresetView = {
  kind: "lastMonth",
  label: "Last month",
  period: { ...nov, label: "Nov 1 – Nov 30, 2026" },
};
const presets = [lastWeek, lastMonth];
const OPENER = /Nov 1 – Nov 30, 2026/;

function mount(onapply = vi.fn()) {
  const view = render(RangePicker, {
    label: "Nov 1 – Nov 30, 2026",
    period: nov,
    preset: "lastMonth",
    presets,
    onapply,
  });
  return { ...view, onapply };
}

describe("RangePicker", () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.setSystemTime(new Date(2026, 11, 13, 12));
  });
  afterEach(() => vi.useRealTimers());

  it("applies a preset", async () => {
    const { getByRole, getByText, queryByRole, onapply } = mount();
    await user.click(getByRole("button", { name: OPENER }));
    expect(getByRole("button", { name: "Last month" })).toHaveAttribute("aria-pressed", "true");
    expect(getByText("November 2026")).toBeInTheDocument();
    expect(getByText("December 2026")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Last week" }));
    await user.click(getByRole("button", { name: "Apply" }));
    expect(onapply).toHaveBeenCalledWith({ start: "2026-12-07", end: "2026-12-13" }, "lastWeek");
    expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
  });

  it("picks a custom range on the calendar; Cancel applies nothing", async () => {
    const { getByRole, queryByRole, getByLabelText, onapply } = mount();
    await user.click(getByRole("button", { name: OPENER }));
    await user.click(getByRole("button", { name: "Tue, Nov 10" }));
    expect(getByRole("button", { name: "Custom range" })).toHaveAttribute("aria-pressed", "true");
    await user.click(getByRole("button", { name: "Fri, Nov 20" }));
    expect(getByLabelText("From")).toHaveValue("Nov 10, 2026");
    expect(getByLabelText("To")).toHaveValue("Nov 20, 2026");
    await user.click(getByRole("button", { name: "Apply" }));
    expect(onapply).toHaveBeenCalledTimes(1);
    expect(onapply).toHaveBeenCalledWith({ start: "2026-11-10", end: "2026-11-20" }, "custom");

    await user.click(getByRole("button", { name: OPENER }));
    expect(getByRole("button", { name: "Last month" })).toHaveAttribute("aria-pressed", "true");
    await user.click(getByRole("button", { name: "Tue, Nov 10" }));
    await user.click(getByRole("button", { name: "Cancel" }));
    expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
    expect(onapply).toHaveBeenCalledTimes(1);
  });

  it("starts a fresh draft when opened from outside", async () => {
    const { getByRole, getByLabelText, queryByRole, rerender, onapply } = mount();
    await rerender({ open: true });
    expect(getByRole("dialog", { name: "Pick a period" })).toBeInTheDocument();
    expect(getByRole("button", { name: "Last month" })).toHaveAttribute("aria-pressed", "true");
    await user.click(getByRole("button", { name: "Tue, Nov 10" }));
    expect(getByLabelText("From")).toHaveValue("Nov 10, 2026");
    await rerender({ open: false });
    expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
    await rerender({ open: true });
    expect(getByRole("button", { name: "Last month" })).toHaveAttribute("aria-pressed", "true");
    expect(getByLabelText("From")).toHaveValue("Nov 1, 2026");
    expect(getByLabelText("To")).toHaveValue("Nov 30, 2026");
    expect(onapply).not.toHaveBeenCalled();
  });

  it("steps the months and closes on Escape without applying", async () => {
    const { getByRole, getByText, queryByRole, onapply } = mount();
    await user.click(getByRole("button", { name: OPENER }));
    await user.click(getByRole("button", { name: "Next month" }));
    expect(getByText("December 2026")).toBeInTheDocument();
    expect(getByText("January 2027")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Previous month" }));
    expect(getByText("November 2026")).toBeInTheDocument();
    await user.keyboard("{Escape}");
    expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
    expect(onapply).not.toHaveBeenCalled();
    expect(getByRole("button", { name: OPENER })).toHaveFocus();
  });
});
