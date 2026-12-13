import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { MonthOverrideStore } from "../../../stores/MonthOverrideStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeMonthOverrideApi } from "../../../stores/__tests__/support/FakeMonthOverrideApi";
import { user } from "../../../test/user";
import MonthOverrides from "../MonthOverrides.svelte";

describe("MonthOverrides", () => {
  let api: FakeMonthOverrideApi;
  let store: MonthOverrideStore;

  beforeEach(() => {
    api = new FakeMonthOverrideApi();
    store = new MonthOverrideStore(api, new ToastStore(), () => undefined);
  });

  it("adds a month with the custom picker and removes it", async () => {
    const { getByRole, getByLabelText, findByText } = render(MonthOverrides, {
      store,
      defaultHours: "145",
    });
    await user.click(getByRole("button", { name: "Add month" }));
    expect(getByLabelText("Required hours")).toHaveValue("145");
    await user.click(getByRole("button", { name: "Month" }));
    await user.click(getByRole("button", { name: "Nov" }));
    await user.clear(getByLabelText("Required hours"));
    await user.type(getByLabelText("Required hours"), "120");
    await user.click(getByRole("button", { name: "Add" }));
    expect(api.set).toHaveBeenCalledWith(expect.stringMatching(/^\d{4}-11$/), "120");
    expect(await findByText(/^Nov \d{4}$/)).toBeInTheDocument();
    await user.click(getByRole("button", { name: /^Remove Nov/ }));
    expect(api.remove).toHaveBeenCalledWith(expect.stringMatching(/^\d{4}-11$/));
  });

  it("keeps the add row open with the message on a refusal", async () => {
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    const { getByRole, findByRole } = render(MonthOverrides, { store, defaultHours: "145" });
    await user.click(getByRole("button", { name: "Add month" }));
    await user.click(getByRole("button", { name: "Add" }));
    expect((await findByRole("alert")).textContent).toBe("Enter whole hours from 0 to 744");
    expect(getByRole("button", { name: "Add" })).toBeInTheDocument();
  });

  it("clears a refusal message when the add row is cancelled and reopened", async () => {
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    const { getByRole, findByRole, queryByRole } = render(MonthOverrides, {
      store,
      defaultHours: "145",
    });
    await user.click(getByRole("button", { name: "Add month" }));
    await user.click(getByRole("button", { name: "Add" }));
    await findByRole("alert");
    await user.click(getByRole("button", { name: "Cancel" }));
    await user.click(getByRole("button", { name: "Add month" }));
    expect(queryByRole("alert")).toBeNull();
  });

  it("keeps a refused row's typed text and message after tabbing away", async () => {
    await store.add("2026-11", "120");
    api.set.mockRejectedValueOnce({
      code: "invalid_input",
      message: "Enter whole hours from 0 to 744",
    });
    const { findByLabelText, findByRole } = render(MonthOverrides, { store, defaultHours: "145" });
    const field = await findByLabelText(/^Required hours for Nov/);
    await user.clear(field);
    await user.type(field, "abc");
    await user.tab();
    expect((await findByRole("alert")).textContent).toBe("Enter whole hours from 0 to 744");
    expect(field).toHaveValue("abc");
  });

  it("keeps a valid row edit shown while the save is in flight", async () => {
    await store.add("2026-11", "120");
    let release: () => void = () => undefined;
    const original = api.set.getMockImplementation()!;
    api.set.mockImplementationOnce(
      (month, hours) =>
        new Promise((resolve) => {
          release = () => resolve(original(month, hours));
        }),
    );
    const { findByLabelText } = render(MonthOverrides, { store, defaultHours: "145" });
    const field = await findByLabelText(/^Required hours for Nov/);
    await user.clear(field);
    await user.type(field, "100");
    await user.tab();
    expect(field).toHaveValue("100");
    release();
    await vi.waitFor(() => expect(field).toHaveValue("100"));
  });
});
