import { render } from "@testing-library/svelte";
import { tick } from "svelte";
import { writable } from "svelte/store";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { CalendarStore } from "../../../stores/CalendarStore";
import { CatalogStore } from "../../../stores/CatalogStore";
import type { Ticker } from "../../../stores/Ticker";
import { ToastStore } from "../../../stores/ToastStore";
import { TrackerStore } from "../../../stores/TrackerStore";
import { FakeCalendarApi } from "../../../stores/__tests__/support/FakeCalendarApi";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { CalendarFixture } from "../../../test/CalendarFixture";
import { user } from "../../../test/user";
import CalendarScreen from "../CalendarScreen.svelte";

const WEEK_LABEL = "Dec 7 – Dec 13, 2026";

describe("CalendarScreen", () => {
  let calendarApi: FakeCalendarApi;
  let trackerApi: FakeTrackerApi;
  let ticker: { now: ReturnType<typeof writable<number>> };
  let onopentracker: ReturnType<typeof vi.fn<() => void>>;

  beforeEach(() => {
    calendarApi = new FakeCalendarApi();
    trackerApi = new FakeTrackerApi();
    ticker = { now: writable(CalendarFixture.AS_OF) };
    onopentracker = vi.fn<() => void>();
  });

  function renderScreen() {
    const toasts = new ToastStore();
    const calendar = new CalendarStore(calendarApi, toasts);
    const tracker = new TrackerStore(trackerApi, toasts, () => void calendar.reload());
    const catalog = new CatalogStore(new FakeCatalogApi(), toasts);
    return render(CalendarScreen, {
      calendar,
      tracker,
      catalog,
      ticker: ticker as unknown as Ticker,
      onopentracker,
    });
  }

  it("draws the week: header, hours, days, today and totals", async () => {
    const { findByRole, getByRole, getByText } = renderScreen();
    expect(await findByRole("button", { name: WEEK_LABEL })).toBeInTheDocument();
    expect(getByRole("heading", { name: "Calendar" })).toBeInTheDocument();
    expect(getByText("07:00")).toBeInTheDocument();
    expect(getByText("19:00")).toBeInTheDocument();
    expect(getByText("Wed 9")).toHaveClass("today");
    expect(getByText("Tue 8")).not.toHaveClass("today");
    expect(getByText("2:30")).toBeInTheDocument();
    expect(getByRole("button", { name: /Sprint/ })).toHaveAttribute(
      "style",
      expect.stringContaining("left: calc(0% + 3px); width: calc(50% - 6px)"),
    );
  });

  it("colours a block from its entry's project colour", async () => {
    const { findByRole } = renderScreen();
    const sprint = await findByRole("button", { name: /Sprint/ });
    const color = CalendarFixture.week().days[1].blocks[0].entry.project_color;
    expect(sprint.getAttribute("style")).toContain(`border-left-color: ${color}`);
  });

  it("a block carries its label and times as a hover title", async () => {
    const { findByRole } = renderScreen();
    const sprint = await findByRole("button", { name: /Sprint/ });
    expect(sprint).toHaveAttribute("title", "Sprint · 09:00–10:30");
  });

  it("‹ › and the week label move between weeks", async () => {
    const { findByRole, getByRole } = renderScreen();
    await user.click(await findByRole("button", { name: "Previous week" }));
    expect(calendarApi.week).toHaveBeenLastCalledWith(-1);
    await user.click(getByRole("button", { name: "Next week" }));
    await user.click(getByRole("button", { name: "Next week" }));
    expect(calendarApi.week).toHaveBeenLastCalledWith(1);
    await user.click(getByRole("button", { name: WEEK_LABEL }));
    expect(calendarApi.week).toHaveBeenLastCalledWith(0);
  });

  it("an empty hour opens Add time for that day and hour, and saving reloads the week", async () => {
    const { findByRole, getByRole, getByLabelText, queryByRole } = renderScreen();
    await user.click(await findByRole("button", { name: "Add time on Tue, Dec 8 at 09:00" }));
    expect(getByRole("dialog", { name: "Add time" })).toBeInTheDocument();
    expect(getByLabelText("From")).toHaveValue("09:00");
    expect(getByLabelText("To")).toHaveValue("10:00");
    expect(queryByRole("button", { name: "Delete" })).toBeNull();
    await user.click(getByRole("button", { name: "Save" }));
    expect(trackerApi.createEntry).toHaveBeenCalledWith(expect.anything(), {
      date: "2026-12-08",
      from: "09:00",
      to: "10:00",
    });
    expect(calendarApi.week).toHaveBeenCalledTimes(2);
  });

  it("a block opens Edit; the running block goes to the tracker", async () => {
    const { findByRole, getByRole, queryByRole } = renderScreen();
    await user.click(await findByRole("button", { name: /Sprint/ }));
    expect(getByRole("dialog", { name: "Edit time entry" })).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Cancel" }));
    await user.click(getByRole("button", { name: /running · 09:12–now/ }));
    expect(onopentracker).toHaveBeenCalled();
    expect(queryByRole("dialog")).toBeNull();
  });

  it("the running block and its day total tick with the clock", async () => {
    const { findByRole, getByText } = renderScreen();
    const running = await findByRole("button", { name: /running/ });
    expect(running).toHaveAttribute("style", expect.stringContaining("height: 38px"));
    ticker.now.set(CalendarFixture.AS_OF + 30 * 60_000);
    await tick();
    expect(running).toHaveAttribute("style", expect.stringContaining("height: 58px"));
    expect(getByText("1:30")).toBeInTheDocument();
  });
});
