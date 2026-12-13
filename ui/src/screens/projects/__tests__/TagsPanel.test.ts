import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { CatalogStore } from "../../../stores/CatalogStore";
import { TagsStore } from "../../../stores/TagsStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeTagsApi } from "../../../stores/__tests__/support/FakeTagsApi";
import { user } from "../../../test/user";
import TagsPanel from "../TagsPanel.svelte";

describe("TagsPanel", () => {
  let tagsApi: FakeTagsApi;
  let catalogApi: FakeCatalogApi;
  let store: TagsStore;

  beforeEach(async () => {
    tagsApi = new FakeTagsApi();
    tagsApi.listRows.mockResolvedValue([FakeTagsApi.row({ id: 1, name: "backend" })]);
    catalogApi = new FakeCatalogApi();
    const toasts = new ToastStore();
    store = new TagsStore(tagsApi, new CatalogStore(catalogApi, toasts), toasts, () => undefined);
    await store.load();
  });

  it("adds with Enter, shows counts and deletes", async () => {
    const { getByLabelText, getByText, getByRole } = render(TagsPanel, { tags: store });
    await user.type(getByLabelText("New tag name"), "bugfix{Enter}");
    expect(catalogApi.createTag).toHaveBeenCalledWith("bugfix");
    expect(getByLabelText("New tag name")).toHaveValue("");
    expect(getByText("2")).toBeInTheDocument();
    await user.click(getByRole("button", { name: "Delete tag backend" }));
    expect(tagsApi.remove).toHaveBeenCalledWith(1);
  });

  it("the button adds too and a failed add keeps the typed name", async () => {
    catalogApi.createTag.mockRejectedValueOnce({ code: "invalid_input", message: "Name is empty" });
    const { getByLabelText, getByRole } = render(TagsPanel, { tags: store });
    await user.type(getByLabelText("New tag name"), "x");
    await user.click(getByRole("button", { name: "+ Add tag" }));
    expect(getByLabelText("New tag name")).toHaveValue("x");
  });

  it("ignores Enter while an add is in flight", async () => {
    let finish: (tag: { id: number; name: string }) => void = () => undefined;
    catalogApi.createTag.mockReturnValueOnce(new Promise((resolve) => (finish = resolve)));
    const { getByLabelText } = render(TagsPanel, { tags: store });
    await user.type(getByLabelText("New tag name"), "ops{Enter}{Enter}");
    expect(catalogApi.createTag).toHaveBeenCalledTimes(1);
    finish({ id: 9, name: "ops" });
  });

  it("shows the empty copy", async () => {
    tagsApi.listRows.mockResolvedValue([]);
    await store.load();
    const { getByText } = render(TagsPanel, { tags: store });
    expect(getByText("No tags yet.")).toBeInTheDocument();
  });
});
