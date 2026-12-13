import { get } from "svelte/store";
import { beforeEach, describe, expect, it, vi, type Mock } from "vitest";
import { CatalogStore } from "../CatalogStore";
import { TagsStore } from "../TagsStore";
import { ToastStore } from "../ToastStore";
import { FakeCatalogApi } from "./support/FakeCatalogApi";
import { FakeTagsApi } from "./support/FakeTagsApi";

describe("TagsStore", () => {
  let api: FakeTagsApi;
  let catalogApi: FakeCatalogApi;
  let toasts: ToastStore;
  let onchange: Mock<() => void>;
  let store: TagsStore;

  beforeEach(async () => {
    api = new FakeTagsApi();
    catalogApi = new FakeCatalogApi();
    toasts = new ToastStore();
    onchange = vi.fn();
    store = new TagsStore(api, new CatalogStore(catalogApi, toasts), toasts, onchange);
    await store.load();
  });

  it("load fills the rows", () => {
    expect(get(store.rows)).toEqual([FakeTagsApi.row()]);
  });

  it("add creates through the catalog and reports an existing tag", async () => {
    catalogApi.createTag.mockResolvedValueOnce({ id: 7, name: "Team" });
    expect(await store.add("team")).toBe(true);
    expect(get(toasts.current)?.text).toBe("Tag “Team” already exists");
    catalogApi.createTag.mockResolvedValueOnce({ id: 8, name: "ops" });
    expect(await store.add("ops")).toBe(true);
    expect(get(toasts.current)?.text).toBe("Tag added");
    expect(api.listRows).toHaveBeenCalledTimes(3);
  });

  it("add returns false when the catalog fails", async () => {
    catalogApi.createTag.mockRejectedValueOnce({ code: "invalid_input", message: "Name is empty" });
    expect(await store.add("")).toBe(false);
    expect(get(toasts.current)?.text).toBe("Name is empty");
  });

  it("remove deletes, reloads the rows and notifies once", async () => {
    await store.remove(FakeTagsApi.row());
    expect(api.remove).toHaveBeenCalledWith(7);
    expect(api.listRows).toHaveBeenCalledTimes(2);
    expect(catalogApi.listTags).not.toHaveBeenCalled();
    expect(onchange).toHaveBeenCalledTimes(1);
    expect(get(toasts.current)?.text).toBe("Tag deleted");
  });

  it("a failed remove toasts and does not notify", async () => {
    api.remove.mockRejectedValueOnce({ code: "not_found", message: "Tag not found" });
    await store.remove(FakeTagsApi.row());
    expect(get(toasts.current)?.text).toBe("Tag not found");
    expect(onchange).not.toHaveBeenCalled();
  });
});
