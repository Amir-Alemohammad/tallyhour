import { render } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { BackupStore } from "../../../stores/BackupStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeBackupApi } from "../../../stores/__tests__/support/FakeBackupApi";
import { DataFixture } from "../../../test/DataFixture";
import { user } from "../../../test/user";
import RestoreDialog from "../RestoreDialog.svelte";

describe("RestoreDialog", () => {
  let api: FakeBackupApi;
  let store: BackupStore;
  let onrestored: Mock<() => void>;

  beforeEach(() => {
    api = new FakeBackupApi();
    onrestored = vi.fn<() => void>();
    store = new BackupStore(api, new ToastStore(), onrestored);
  });

  it("shows what the backup holds and replaces only on confirm", async () => {
    const { getByRole, getByText } = render(RestoreDialog, { store });
    await store.pickRestore();
    await tick();
    expect(getByRole("dialog", { name: "Restore from backup" })).toBeInTheDocument();
    expect(getByText("backup.json")).toBeInTheDocument();
    expect(getByText("Dec 13, 2026 10:15")).toBeInTheDocument();
    expect(getByText(/replaces all data/)).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Cancel" }));
    expect(api.cancelRestore).toHaveBeenCalled();
    expect(api.confirmRestore).not.toHaveBeenCalled();
    await store.pickRestore();
    await tick();
    await user.click(getByRole("button", { name: "Replace all data" }));
    expect(api.confirmRestore).toHaveBeenCalledTimes(1);
    await vi.waitFor(() => expect(onrestored).toHaveBeenCalledTimes(1));
  });

  it("Close, Cancel and Replace are disabled while the restore runs", async () => {
    const { getByRole } = render(RestoreDialog, { store });
    await store.pickRestore();
    await tick();
    let release!: (v: ReturnType<typeof DataFixture.restoreDone>) => void;
    api.confirmRestore.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const running = store.confirmRestore();
    await tick();
    expect(getByRole("button", { name: "Close" })).toBeDisabled();
    expect(getByRole("button", { name: "Cancel" })).toBeDisabled();
    expect(getByRole("button", { name: "Replace all data" })).toBeDisabled();
    await user.keyboard("{Escape}");
    expect(api.cancelRestore).not.toHaveBeenCalled();
    release(DataFixture.restoreDone());
    await running;
  });
});
