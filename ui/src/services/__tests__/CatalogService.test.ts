import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { CatalogService } from "../CatalogService";
import { ThemeService } from "../ThemeService";
import { TauriBridge } from "../TauriBridge";

afterEach(() => clearMocks());

function record(): Array<[string, unknown]> {
  const calls: Array<[string, unknown]> = [];
  mockIPC((cmd, args) => {
    calls.push([cmd, args]);
    return null;
  });
  return calls;
}

describe("CatalogService and ThemeService", () => {
  it("sends snake_case argument keys", async () => {
    const calls = record();
    const catalog = new CatalogService();
    await catalog.listProjects(false);
    await catalog.listTags();
    await catalog.createProject("Ops");
    await catalog.createTag("x");
    const theme = new ThemeService();
    await theme.getTheme();
    await theme.setTheme("light");
    expect(calls).toEqual([
      ["list_projects", { include_archived: false }],
      ["list_tags", {}],
      ["create_project", { name: "Ops" }],
      ["create_tag", { name: "x" }],
      ["get_theme", {}],
      ["set_theme", { theme: "light" }],
    ]);
  });

  it("passes an AppErrorPayload through and wraps anything else", async () => {
    mockIPC(() => {
      throw { code: "duplicate_name", message: "name already exists: Ops" };
    });
    await expect(new CatalogService().createProject("Ops")).rejects.toEqual({
      code: "duplicate_name",
      message: "name already exists: Ops",
    });
    expect(TauriBridge.toPayload("boom")).toEqual({ code: "internal", message: "boom" });
  });
});
