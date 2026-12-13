import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { MonthOverrideStore } from "../../../stores/MonthOverrideStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeMonthOverrideApi } from "../../../stores/__tests__/support/FakeMonthOverrideApi";
import { ReportFixture } from "../../../test/ReportFixture";
import { user } from "../../../test/user";
import type { ReportKpis } from "../../../types/generated/ReportKpis";
import KpiTiles from "../KpiTiles.svelte";

const EDIT = "Edit required hours for Nov 2026";
const FIELD = "Required hours for Nov 2026";

describe("KpiTiles", () => {
  let api: FakeMonthOverrideApi;
  let overrides: MonthOverrideStore;
  const kpis = (patch: Partial<ReportKpis["required_note"]> = {}): ReportKpis => {
    const base = ReportFixture.view().kpis;
    return { ...base, required_note: { ...base.required_note, ...patch } };
  };

  beforeEach(() => {
    api = new FakeMonthOverrideApi();
    overrides = new MonthOverrideStore(api, new ToastStore(), () => undefined);
  });

  it("renders the four tiles like the mockup", () => {
    const { getByText, getByRole } = render(KpiTiles, { kpis: kpis(), overrides });
    expect(getByText("27 entries · 104% of required")).toBeInTheDocument();
    expect(getByRole("progressbar")).toHaveAttribute("aria-valuenow", "100");
    expect(getByText("Extra hours")).toBeInTheDocument();
    expect(getByText("Paid at 1×")).toBeInTheDocument();
    expect(getByText("2,703.10")).toBeInTheDocument();
    expect(getByText("Monthly salary, overtime at 1×")).toBeInTheDocument();
    expect(getByText("145h · default")).toBeInTheDocument();
  });

  it("edits this month's required hours inline", async () => {
    const { getByRole, getByLabelText, queryByLabelText, queryByRole } = render(KpiTiles, {
      kpis: kpis(),
      overrides,
    });
    await user.click(getByRole("button", { name: EDIT }));
    const field = getByLabelText(FIELD);
    expect(field).toHaveValue("145");
    await user.clear(field);
    await user.type(field, "120");
    await user.click(getByRole("button", { name: "Save" }));
    expect(api.set).toHaveBeenCalledWith("2026-11", "120");
    expect(queryByLabelText(FIELD)).toBeNull();
    expect(queryByRole("button", { name: "Use default" })).toBeNull();
  });

  it("Enter in the hours field saves like Save", async () => {
    const { getByRole, getByLabelText, queryByLabelText } = render(KpiTiles, {
      kpis: kpis(),
      overrides,
    });
    await user.click(getByRole("button", { name: EDIT }));
    const field = getByLabelText(FIELD);
    await user.clear(field);
    await user.type(field, "120{Enter}");
    expect(api.set).toHaveBeenCalledWith("2026-11", "120");
    expect(queryByLabelText(FIELD)).toBeNull();
  });

  it("a refused value keeps the editor open with the message", async () => {
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    const { getByRole, getByLabelText, findByText } = render(KpiTiles, {
      kpis: kpis(),
      overrides,
    });
    await user.click(getByRole("button", { name: EDIT }));
    await user.clear(getByLabelText(FIELD));
    await user.type(getByLabelText(FIELD), "999");
    await user.click(getByRole("button", { name: "Save" }));
    expect(await findByText("Enter whole hours from 0 to 744")).toBeInTheDocument();
    expect(getByLabelText(FIELD)).toHaveValue("999");
  });

  it("Use default removes an override", async () => {
    const { getByRole, queryByLabelText } = render(KpiTiles, {
      kpis: kpis({ overridden: true }),
      overrides,
    });
    await user.click(getByRole("button", { name: EDIT }));
    await user.click(getByRole("button", { name: "Use default" }));
    expect(api.remove).toHaveBeenCalledWith("2026-11");
    expect(queryByLabelText(FIELD)).toBeNull();
  });

  it("Cancel closes the editor and drops the message", async () => {
    api.set.mockRejectedValueOnce({ code: "invalid_input", message: "Enter whole hours" });
    const { getByRole, getByLabelText, findByText, queryByText, queryByLabelText } = render(
      KpiTiles,
      { kpis: kpis(), overrides },
    );
    await user.click(getByRole("button", { name: EDIT }));
    await user.clear(getByLabelText(FIELD));
    await user.type(getByLabelText(FIELD), "9");
    await user.click(getByRole("button", { name: "Save" }));
    await findByText("Enter whole hours");
    await user.click(getByRole("button", { name: "Cancel" }));
    expect(queryByLabelText(FIELD)).toBeNull();
    expect(queryByText("Enter whole hours")).toBeNull();
  });

  it("closes the editor when the period moves to another month", async () => {
    const { getByRole, getByLabelText, queryByLabelText, rerender } = render(KpiTiles, {
      kpis: kpis(),
      overrides,
    });
    await user.click(getByRole("button", { name: EDIT }));
    await user.clear(getByLabelText(FIELD));
    await user.type(getByLabelText(FIELD), "120");
    await user.tab();
    await rerender({
      kpis: kpis({ month: "2026-10", month_label: "Oct 2026", hours: 150 }),
      overrides,
    });
    expect(queryByLabelText(FIELD)).toBeNull();
    expect(queryByLabelText("Required hours for Oct 2026")).toBeNull();
    await user.click(getByRole("button", { name: "Edit required hours for Oct 2026" }));
    expect(getByLabelText("Required hours for Oct 2026")).toHaveValue("150");
  });

  it("keeps the editor and typed text when the same month's kpis are rebuilt", async () => {
    const { getByRole, getByLabelText, rerender } = render(KpiTiles, {
      kpis: kpis(),
      overrides,
    });
    await user.click(getByRole("button", { name: EDIT }));
    await user.clear(getByLabelText(FIELD));
    await user.type(getByLabelText(FIELD), "120");
    await user.tab();
    await rerender({ kpis: kpis(), overrides });
    expect(getByLabelText(FIELD)).toHaveValue("120");
  });

  it("no Edit link outside a single month", () => {
    const { queryByRole, getByText } = render(KpiTiles, {
      kpis: kpis({
        text: "145 h a month, spread over working days",
        month: null,
        month_label: null,
      }),
      overrides,
    });
    expect(getByText("145 h a month, spread over working days")).toBeInTheDocument();
    expect(queryByRole("button", { name: /Edit required hours/ })).toBeNull();
  });
});
