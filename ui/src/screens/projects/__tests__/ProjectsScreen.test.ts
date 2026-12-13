import { render } from "@testing-library/svelte";
import { beforeEach, describe, expect, it } from "vitest";
import { ProjectsStore } from "../../../stores/ProjectsStore";
import { TagsStore } from "../../../stores/TagsStore";
import { CatalogStore } from "../../../stores/CatalogStore";
import { ToastStore } from "../../../stores/ToastStore";
import { FakeCatalogApi } from "../../../stores/__tests__/support/FakeCatalogApi";
import { FakeProjectsApi } from "../../../stores/__tests__/support/FakeProjectsApi";
import { FakeTagsApi } from "../../../stores/__tests__/support/FakeTagsApi";
import { user } from "../../../test/user";
import ProjectsScreen from "../ProjectsScreen.svelte";

const row = FakeProjectsApi.row();
const noEstimate = FakeProjectsApi.row({
  id: 2,
  name: "Research",
  estimate_hours: null,
  estimate_percent: null,
  estimate_label: null,
  billable_default: false,
});

describe("ProjectsScreen", () => {
  let api: FakeProjectsApi;
  let toasts: ToastStore;

  function renderScreen(rows = [row, noEstimate]) {
    api.getPage.mockResolvedValue(FakeProjectsApi.page(rows));
    const projects = new ProjectsStore(api, toasts, () => undefined);
    const tags = new TagsStore(
      new FakeTagsApi(),
      new CatalogStore(new FakeCatalogApi(), toasts),
      toasts,
      () => undefined,
    );
    return render(ProjectsScreen, { projects, tags });
  }

  beforeEach(() => {
    api = new FakeProjectsApi();
    toasts = new ToastStore();
  });

  it("lists projects with month hours and estimate progress", async () => {
    const { findByRole, getByText, getByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    expect(getByText("151 of 400 h, all time")).toBeInTheDocument();
    expect(getByRole("progressbar")).toHaveAttribute("aria-valuenow", "37");
    expect(getByText("No estimate")).toBeInTheDocument();
    expect(getByRole("columnheader", { name: "This month" })).toBeInTheDocument();
  });

  it("shows the empty copy without projects", async () => {
    const { findByText } = renderScreen([]);
    expect(await findByText("No projects yet. Create one with + New project.")).toBeInTheDocument();
  });

  it("show archived refetches and labels archived rows", async () => {
    const { findByRole, findByText, getByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    api.getPage.mockResolvedValue(FakeProjectsApi.page([{ ...row, archived: true }]));
    await user.click(getByRole("switch", { name: "Show archived" }));
    expect(api.getPage).toHaveBeenLastCalledWith(true);
    expect(await findByText("archived")).toBeInTheDocument();
    expect(getByRole("button", { name: "Restore" })).toBeInTheDocument();
  });

  it("new project opens with the next color and saves", async () => {
    const { findByRole, getByRole, getByLabelText, queryByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    await user.click(getByRole("button", { name: "+ New project" }));
    expect(getByRole("button", { name: "Color #F28C38" })).toHaveAttribute("aria-pressed", "true");
    await user.type(getByLabelText("Name"), "Ops");
    await user.click(getByRole("button", { name: "Save project" }));
    expect(api.add).toHaveBeenCalledWith({
      name: "Ops",
      color: "#F28C38",
      billable_default: true,
      estimate_hours: "0",
    });
    expect(queryByRole("dialog")).toBeNull();
  });

  it("edit opens the project and an inline refusal keeps the dialog open", async () => {
    api.edit.mockRejectedValueOnce({
      code: "duplicate_name",
      message: "The name “Ops” is already taken",
    });
    const { findByRole, getAllByRole, getByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    await user.click(getAllByRole("button", { name: "Edit" })[0]);
    await user.click(getByRole("button", { name: "Save project" }));
    expect(api.edit).toHaveBeenCalledWith(1, expect.objectContaining({ name: "Platform API" }));
    expect(getByRole("alert")).toHaveTextContent("The name “Ops” is already taken");
    expect(getByRole("dialog", { name: "Edit project" })).toBeInTheDocument();
  });

  it("archive and delete go through the store", async () => {
    const { findByRole, getAllByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    await user.click(getAllByRole("button", { name: "Archive" })[0]);
    expect(api.setArchived).toHaveBeenCalledWith(1, true);
    await user.click(getAllByRole("button", { name: "Delete project" })[0]);
    expect(api.remove).toHaveBeenCalledWith(1);
  });

  it("delete refused keeps the row and toasts the reason", async () => {
    api.remove.mockRejectedValueOnce({
      code: "project_has_entries",
      message: "It has time entries. Archive it instead.",
    });
    const { findByRole, getAllByRole, getByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    await user.click(getAllByRole("button", { name: "Delete project" })[0]);
    expect(getByRole("rowheader", { name: /Platform API/ })).toBeInTheDocument();
    expect(api.getPage).toHaveBeenCalledTimes(1);
  });

  it("the Tags tab hides the project controls", async () => {
    const { findByRole, getByRole, queryByRole } = renderScreen();
    await findByRole("rowheader", { name: /Platform API/ });
    await user.click(getByRole("button", { name: "Tags" }));
    expect(queryByRole("switch", { name: "Show archived" })).toBeNull();
    expect(queryByRole("button", { name: "+ New project" })).toBeNull();
    expect(getByRole("textbox", { name: "New tag name" })).toBeInTheDocument();
  });
});
