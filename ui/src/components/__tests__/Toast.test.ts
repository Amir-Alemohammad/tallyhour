import { render } from "@testing-library/svelte";
import { describe, expect, it, vi } from "vitest";
import { ToastStore } from "../../stores/ToastStore";
import { user } from "../../test/user";
import Toast from "../Toast.svelte";

describe("Toast", () => {
  it("renders nothing without a toast and the text in a status box with one", () => {
    const store = new ToastStore();
    const { queryByRole, getByRole } = render(Toast, { store });
    expect(queryByRole("status")).toBeNull();
    store.show("Timer started");
    return vi.waitFor(() => expect(getByRole("status")).toHaveTextContent("Timer started"));
  });

  it("Undo runs the action and dismisses", async () => {
    const run = vi.fn();
    const store = new ToastStore();
    store.show("Entry deleted", { label: "Undo", run });
    const { getByRole, queryByRole } = render(Toast, { store });
    await user.click(getByRole("button", { name: "Undo" }));
    expect(run).toHaveBeenCalledOnce();
    expect(queryByRole("status")).toBeNull();
  });
});
