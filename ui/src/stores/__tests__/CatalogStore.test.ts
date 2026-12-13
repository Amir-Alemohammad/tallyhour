import { get } from "svelte/store";
import { beforeEach, describe, expect, it } from "vitest";
import { CatalogStore } from "../CatalogStore";
import { ToastStore } from "../ToastStore";
import { FakeCatalogApi } from "./support/FakeCatalogApi";

describe("CatalogStore", () => {
  let api: FakeCatalogApi;
  let toasts: ToastStore;
  let store: CatalogStore;

  beforeEach(() => {
    api = new FakeCatalogApi();
    toasts = new ToastStore();
    store = new CatalogStore(api, toasts);
  });

  it("load keeps archived projects and the tags", async () => {
    api.listProjects.mockResolvedValue([FakeCatalogApi.project({ archived: true })]);
    api.listTags.mockResolvedValue([{ id: 2, name: "deep" }]);
    await store.load();
    expect(api.listProjects).toHaveBeenCalledWith(true);
    expect(get(store.projects)).toHaveLength(1);
    expect(get(store.tags)).toEqual([{ id: 2, name: "deep" }]);
  });

  it("createProject returns the project, toasts and reloads", async () => {
    const created = await store.createProject("Research");
    expect(created?.name).toBe("Research");
    expect(get(toasts.current)?.text).toBe("Project “Research” created");
    expect(api.listProjects).toHaveBeenCalledTimes(1);
  });

  it("a duplicate project toasts the message and returns null", async () => {
    api.createProject.mockRejectedValue({ code: "duplicate_name", message: "Project name taken" });
    expect(await store.createProject("Research")).toBeNull();
    expect(get(toasts.current)?.text).toBe("Project name taken");
  });

  it("createTag reloads the tags and returns the tag", async () => {
    api.listTags.mockResolvedValue([{ id: 7, name: "deep" }]);
    expect(await store.createTag("deep")).toEqual({ id: 7, name: "deep" });
    expect(get(store.tags)).toEqual([{ id: 7, name: "deep" }]);
  });

  it("a failing tag create toasts the message and returns null", async () => {
    api.createTag.mockRejectedValue({ code: "duplicate_name", message: "Tag name taken" });
    expect(await store.createTag("deep")).toBeNull();
    expect(get(toasts.current)?.text).toBe("Tag name taken");
  });
});
