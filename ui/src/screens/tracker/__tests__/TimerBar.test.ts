import { render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CatalogStore } from "../../../stores/CatalogStore";
import { Ticker } from "../../../stores/Ticker";
import { ToastStore } from "../../../stores/ToastStore";
import { TrackerStore } from "../../../stores/TrackerStore";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { user } from "../../../test/user";
import TimerBar from "../TimerBar.svelte";

const trackerApi = new FakeTrackerApi();

async function renderBar() {
  const toasts = new ToastStore();
  const tracker = new TrackerStore(trackerApi, toasts);
  await tracker.load();
  return render(TimerBar, {
    tracker,
    catalog: new CatalogStore(new FakeCatalogApi(), toasts),
    ticker: new Ticker(),
  });
}

describe("TimerBar", () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    vi.setSystemTime(new Date("2026-12-11T10:24:05"));
    vi.clearAllMocks();
    trackerApi.getRunning.mockResolvedValue(null);
  });
  afterEach(() => vi.useRealTimers());

  it("toggles billable", async () => {
    const { getByRole } = await renderBar();
    const billable = getByRole("button", { name: "Billable" });
    expect(billable).toHaveAttribute("aria-pressed", "true");
    await user.click(billable);
    expect(billable).toHaveAttribute("aria-pressed", "false");
  });

  it("stops and discards a running entry", async () => {
    trackerApi.getRunning.mockResolvedValue(
      FakeTrackerApi.view({ start_utc_ms: Date.now() - 60_000, end_utc_ms: null }),
    );
    const { getByRole } = await renderBar();
    await user.click(getByRole("button", { name: "Discard running entry" }));
    expect(trackerApi.discardTimer).toHaveBeenCalled();
  });

  it("hides the clock in manual mode", async () => {
    const { getByRole, queryByText } = await renderBar();
    await user.click(getByRole("button", { name: "Manual entry mode" }));
    expect(queryByText("0:00:00")).toBeNull();
  });
});
