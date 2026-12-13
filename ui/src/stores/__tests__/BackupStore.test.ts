import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { DataFixture } from "../../test/DataFixture";
import { BackupStore } from "../BackupStore";
import { ToastStore } from "../ToastStore";
import { FakeBackupApi } from "./support/FakeBackupApi";

describe("BackupStore", () => {
  let api: FakeBackupApi;
  let toasts: ToastStore;
  let onrestored: Mock<() => void>;
  let store: BackupStore;

  beforeEach(() => {
    api = new FakeBackupApi();
    toasts = new ToastStore();
    onrestored = vi.fn<() => void>();
    store = new BackupStore(api, toasts, onrestored);
  });

  it("saves a backup and toasts its name", async () => {
    api.save.mockResolvedValue({
      file_name: "tallyhour-backup-2026-12-13.json",
      path: "/home/u/tallyhour-backup-2026-12-13.json",
    });
    await store.save();
    expect(get(toasts.current)?.text).toBe("Saved tallyhour-backup-2026-12-13.json");
  });

  it("a cancelled save toasts nothing", async () => {
    api.save.mockResolvedValue(null);
    await store.save();
    expect(get(toasts.current)).toBeNull();
  });

  it("restores after confirm and reloads everything", async () => {
    await store.pickRestore();
    expect(get(store.restore)?.warning).toContain("replaces all data");
    await store.confirmRestore();
    expect(get(toasts.current)?.text).toBe(
      "Backup restored. The old data was saved as tallyhour-before-restore-2026-12-13_101500.db",
    );
    expect(get(store.restore)).toBeNull();
    expect(onrestored).toHaveBeenCalledTimes(1);
  });

  it("a refused restore closes with the reason and reloads nothing", async () => {
    await store.pickRestore();
    api.confirmRestore.mockRejectedValue({
      code: "invalid_input",
      message: "This backup is damaged, so nothing was restored",
    });
    await store.confirmRestore();
    expect(get(toasts.current)?.text).toBe("This backup is damaged, so nothing was restored");
    expect(get(store.restore)).toBeNull();
    expect(api.cancelRestore).not.toHaveBeenCalled();
    expect(onrestored).not.toHaveBeenCalled();
  });

  it("cancel clears the preview and the staged file", async () => {
    await store.pickRestore();
    await store.cancelRestore();
    expect(get(store.restore)).toBeNull();
    expect(api.cancelRestore).toHaveBeenCalledTimes(1);
  });

  it("cancel does nothing while a restore runs, and a second confirm is ignored", async () => {
    await store.pickRestore();
    let release!: (v: ReturnType<typeof DataFixture.restoreDone>) => void;
    api.confirmRestore.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const running = store.confirmRestore();
    await store.confirmRestore();
    await store.cancelRestore();
    expect(api.cancelRestore).not.toHaveBeenCalled();
    expect(get(store.restore)).not.toBeNull();
    release(DataFixture.restoreDone());
    await running;
    expect(api.confirmRestore).toHaveBeenCalledTimes(1);
    expect(onrestored).toHaveBeenCalledTimes(1);
  });

  it("is not busy after a failed restore", async () => {
    await store.pickRestore();
    api.confirmRestore.mockRejectedValue({ code: "invalid_input", message: "damaged" });
    await store.confirmRestore();
    expect(get(store.busy)).toBe(false);
  });
});
