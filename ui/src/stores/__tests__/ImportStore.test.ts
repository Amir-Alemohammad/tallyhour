import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { DataFixture } from "../../test/DataFixture";
import type { ImportPreview } from "../../types/generated/ImportPreview";
import { ImportStore } from "../ImportStore";
import { ToastStore } from "../ToastStore";
import { FakeImportApi } from "./support/FakeImportApi";

describe("ImportStore", () => {
  let api: FakeImportApi;
  let toasts: ToastStore;
  let onimported: Mock<() => void>;
  let store: ImportStore;

  beforeEach(() => {
    api = new FakeImportApi();
    toasts = new ToastStore();
    onimported = vi.fn<() => void>();
    store = new ImportStore(api, toasts, onimported);
  });

  it("picks, previews and commits once", async () => {
    await store.pick();
    expect(get(store.preview)?.import_label).toBe("Import 2 entries");
    await store.confirm();
    expect(api.commit).toHaveBeenCalledWith("month_first");
    expect(get(toasts.current)?.text).toBe(
      "Imported 2 entries from Clockify · 1 new project · 2 new tags",
    );
    expect(get(store.preview)).toBeNull();
    expect(onimported).toHaveBeenCalledTimes(1);
  });

  it("asks for the order and cannot confirm before it", async () => {
    api.pick.mockResolvedValue(DataFixture.askingPreview());
    await store.pick();
    await store.confirm();
    expect(api.commit).not.toHaveBeenCalled();
    await store.chooseOrder("day_first");
    expect(api.preview).toHaveBeenCalledWith("day_first");
  });

  it("a cancelled dialog and a second click open nothing", async () => {
    let release!: (v: ImportPreview | null) => void;
    api.pick.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const first = store.pick();
    await store.pick();
    release(null);
    await first;
    expect(api.pick).toHaveBeenCalledTimes(1);
    expect(get(store.preview)).toBeNull();
    expect(get(toasts.current)).toBeNull();
  });

  it("a failed commit keeps the preview and toasts", async () => {
    await store.pick();
    api.commit.mockRejectedValue({ code: "invalid_input", message: "Nothing new to import" });
    await store.confirm();
    expect(get(toasts.current)?.text).toBe("Nothing new to import");
    expect(get(store.preview)).not.toBeNull();
    expect(onimported).not.toHaveBeenCalled();
  });

  it("a refused commit fetches the preview again in the same order", async () => {
    await store.pick();
    const nothingNew = DataFixture.importPreview({
      import_label: "Nothing new to import",
      can_import: false,
    });
    api.preview.mockResolvedValue(nothingNew);
    api.commit.mockRejectedValue({ code: "invalid_input", message: "Nothing new to import" });
    await store.confirm();
    expect(api.preview).toHaveBeenCalledExactlyOnceWith("month_first");
    expect(get(store.preview)).toEqual(nothingNew);
    expect(get(toasts.current)?.text).toBe("Nothing new to import");
    expect(get(store.busy)).toBe(false);
  });

  it("a failed refresh after a failed commit keeps the commit's toast and the old preview", async () => {
    await store.pick();
    const shown = get(store.preview);
    api.commit.mockRejectedValue({ code: "invalid_input", message: "Nothing new to import" });
    api.preview.mockRejectedValue({ code: "invalid_input", message: "Pick the file again" });
    await store.confirm();
    expect(api.preview).toHaveBeenCalledTimes(1);
    expect(get(store.preview)).toBe(shown);
    expect(get(toasts.current)?.text).toBe("Nothing new to import");
  });

  it("cancel clears the preview and the staged file", async () => {
    await store.pick();
    await store.cancel();
    expect(get(store.preview)).toBeNull();
    expect(api.cancel).toHaveBeenCalledTimes(1);
  });

  it("cancel does nothing while a commit runs", async () => {
    await store.pick();
    let release!: (v: ReturnType<typeof DataFixture.importDone>) => void;
    api.commit.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const running = store.confirm();
    expect(get(store.busy)).toBe(true);
    await store.cancel();
    expect(api.cancel).not.toHaveBeenCalled();
    expect(get(store.preview)).not.toBeNull();
    release(DataFixture.importDone());
    await running;
    expect(onimported).toHaveBeenCalledTimes(1);
    expect(get(store.busy)).toBe(false);
  });

  it("a failed pick toasts and opens nothing", async () => {
    api.pick.mockRejectedValue({ code: "invalid_input", message: "That file has no rows" });
    await store.pick();
    expect(get(toasts.current)?.text).toBe("That file has no rows");
    expect(get(store.preview)).toBeNull();
  });

  it("a double confirm sends one commit", async () => {
    await store.pick();
    let release!: (v: ReturnType<typeof DataFixture.importDone>) => void;
    api.commit.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const first = store.confirm();
    await store.confirm();
    release(DataFixture.importDone());
    await first;
    expect(api.commit).toHaveBeenCalledTimes(1);
    expect(onimported).toHaveBeenCalledTimes(1);
  });

  it("choosing an order is ignored while another request runs", async () => {
    api.pick.mockResolvedValue(DataFixture.askingPreview());
    await store.pick();
    let release!: (v: ImportPreview) => void;
    api.preview.mockImplementationOnce(() => new Promise((r) => (release = r)));
    const first = store.chooseOrder("day_first");
    await store.chooseOrder("month_first");
    release(DataFixture.importPreview());
    await first;
    expect(api.preview).toHaveBeenCalledTimes(1);
    expect(api.preview).toHaveBeenCalledWith("day_first");
  });

  it("is not busy after a failed commit", async () => {
    await store.pick();
    api.commit.mockRejectedValue({ code: "invalid_input", message: "Nothing new to import" });
    await store.confirm();
    expect(get(store.busy)).toBe(false);
  });
});
