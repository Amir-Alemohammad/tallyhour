import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { FakeZoneApi } from "../../../stores/__tests__/support/FakeZoneApi";
import { ToastStore } from "../../../stores/ToastStore";
import { ZoneStore } from "../../../stores/ZoneStore";
import { user } from "../../../test/user";
import { ZoneFixture } from "../../../test/ZoneFixture";
import TimeZoneCard from "../TimeZoneCard.svelte";

describe("TimeZoneCard", () => {
  let api: FakeZoneApi;
  let store: ZoneStore;

  async function mount() {
    await store.load();
    return render(TimeZoneCard, { zone: store });
  }

  beforeEach(() => {
    api = new FakeZoneApi();
    api.listTimeZones.mockResolvedValue(ZoneFixture.options());
    store = new ZoneStore(api, new ToastStore());
  });

  it("shows System first with the system name", async () => {
    const { findAllByRole, getByRole } = await mount();
    const rows = await findAllByRole("option");
    expect(rows[0]).toHaveTextContent("System (Europe/Madrid)");
    expect(rows[0]).toHaveAttribute("aria-selected", "true");
    expect(getByRole("heading", { name: "Time zone" })).toBeInTheDocument();
  });

  it("filter narrows to Asia/Tehran", async () => {
    const { findAllByRole, getByRole } = await mount();
    await findAllByRole("option");
    await user.type(getByRole("textbox", { name: "Search time zones" }), "tehr");
    const rows = await findAllByRole("option");
    expect(rows).toHaveLength(1);
    expect(rows[0]).toHaveTextContent("Asia/Tehran (UTC+03:30)");
  });

  it("picking calls choose with the name", async () => {
    const { findByRole } = await mount();
    await user.click(await findByRole("option", { name: /Asia\/Tehran/ }));
    expect(api.setTimeZone).toHaveBeenCalledWith("Asia/Tehran");
  });

  it("picking System calls choose with null", async () => {
    await store.choose("Asia/Tehran");
    api.setTimeZone.mockClear();
    const { findByRole } = await mount();
    await user.click(await findByRole("option", { name: /System/ }));
    expect(api.setTimeZone).toHaveBeenCalledWith(null);
  });

  it("ArrowDown moves focus to the next row and only one row is a Tab stop", async () => {
    const { findAllByRole } = await mount();
    const rows = await findAllByRole("option");
    expect(rows.filter((row) => row.tabIndex === 0)).toHaveLength(1);
    rows[0].focus();
    await user.keyboard("{ArrowDown}");
    expect(rows[1]).toHaveFocus();
  });

  it("shows the warning text", async () => {
    const { getByText } = await mount();
    expect(
      getByText(
        "Existing entries will be shown in the new zone. Entries near midnight may move to another day, which can change monthly totals.",
      ),
    ).toBeInTheDocument();
  });
});
