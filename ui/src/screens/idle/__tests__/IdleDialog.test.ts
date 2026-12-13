import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { IdleStore } from "../../../stores/IdleStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeIdleApi } from "../../../stores/__tests__/support/FakeIdleApi";
import { FakeTrackerApi } from "../../../stores/__tests__/support/FakeTrackerApi";
import { user } from "../../../test/user";
import IdleDialog from "../IdleDialog.svelte";

describe("IdleDialog", () => {
  let api: FakeIdleApi;
  let store: IdleStore;

  beforeEach(() => {
    api = new FakeIdleApi();
    api.resolve.mockResolvedValue(FakeTrackerApi.view());
    store = new IdleStore(api, new ToastStore(), vi.fn<() => void>());
  });

  it("shows nothing until a prompt is open", () => {
    const { queryByRole } = render(IdleDialog, { idle: store });
    expect(queryByRole("dialog")).toBeNull();
  });

  it("shows the mockup's prompt and resolves each choice", async () => {
    const { getByRole, getByText, queryByRole } = render(IdleDialog, { idle: store });
    store.show(FakeIdleApi.prompt());
    expect(await vi.waitFor(() => getByRole("dialog", { name: "You were away" }))).toBeVisible();
    expect(getByRole("heading", { name: "You were away for 12 min" })).toBeInTheDocument();
    expect(
      getByText(
        "Your computer was idle since 14:20 while the timer was running on Platform API. What should happen to that time?",
      ),
    ).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Remove the idle time and keep going" }));
    expect(api.resolve).toHaveBeenCalledWith(1, "trim");
    expect(queryByRole("dialog")).toBeNull();
  });

  it.each([
    ["Keep the time", "keep"],
    ["Remove it and stop the timer", "stop"],
  ] as const)("%s resolves %s", async (label, choice) => {
    const { getByRole } = render(IdleDialog, { idle: store });
    store.show(FakeIdleApi.prompt());
    await user.click(await vi.waitFor(() => getByRole("button", { name: label })));
    expect(api.resolve).toHaveBeenCalledWith(1, choice);
  });

  it("Escape keeps the time", async () => {
    const { getByRole, queryByRole } = render(IdleDialog, { idle: store });
    store.show(FakeIdleApi.prompt());
    await vi.waitFor(() => getByRole("dialog", { name: "You were away" }));
    await user.keyboard("{Escape}");
    expect(api.resolve).toHaveBeenCalledWith(1, "keep");
    expect(queryByRole("dialog")).toBeNull();
  });
});
