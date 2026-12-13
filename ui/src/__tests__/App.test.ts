import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { render } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { FakeMedia } from "../stores/__tests__/support/FakeMedia";
import { FakeProjectsApi } from "../stores/__tests__/support/FakeProjectsApi";
import { FakeTagsApi } from "../stores/__tests__/support/FakeTagsApi";
import { user } from "../test/user";
import App from "../App.svelte";

/** Replies to every command App sends at start-up and on the Projects screen. */
function reply(command: string): unknown {
  const replies: Record<string, unknown> = {
    get_theme: "system",
    list_projects: [],
    list_tags: [],
    get_running: null,
    list_recent: { days: [], day_count: 0, has_more: false },
    week_total: { minutes: 0 },
    get_projects_page: FakeProjectsApi.page(),
    set_project_archived: { ...FakeProjectsApi.row(), archived: true },
    delete_tag: true,
    list_tag_rows: [FakeTagsApi.row({ id: 1, name: "backend" })],
  };
  return replies[command] ?? null;
}

describe("App", () => {
  let commands: string[];

  beforeEach(() => {
    vi.stubGlobal("matchMedia", () => new FakeMedia(false));
    commands = [];
    mockIPC((command) => {
      commands.push(command);
      return reply(command);
    });
  });
  afterEach(() => {
    clearMocks();
    vi.unstubAllGlobals();
  });

  async function openProjects() {
    const view = render(App);
    await user.click(view.getByRole("button", { name: "Projects" }));
    await view.findByRole("rowheader", { name: /Platform API/ });
    return view;
  }

  function countOf(command: string): number {
    return commands.filter((name) => name === command).length;
  }

  it("a project change reloads the catalog and the tracker", async () => {
    const { getAllByRole } = await openProjects();
    const before = { catalog: countOf("list_projects"), tracker: countOf("list_recent") };
    await user.click(getAllByRole("button", { name: "Archive" })[0]);
    await vi.waitFor(() => expect(countOf("list_projects")).toBe(before.catalog + 1));
    expect(countOf("list_recent")).toBe(before.tracker + 1);
  });

  it("a tag deletion reloads the catalog and the tracker", async () => {
    const { getByRole } = await openProjects();
    await user.click(getByRole("button", { name: "Tags" }));
    const before = { catalog: countOf("list_tags"), tracker: countOf("list_recent") };
    await user.click(await vi.waitFor(() => getByRole("button", { name: "Delete tag backend" })));
    await vi.waitFor(() => expect(countOf("list_tags")).toBe(before.catalog + 1));
    expect(countOf("list_recent")).toBe(before.tracker + 1);
  });
});
