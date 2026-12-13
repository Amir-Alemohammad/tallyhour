import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, describe, expect, it } from "vitest";
import { IpcRecorder } from "../../test/IpcRecorder";
import { CatalogService } from "../CatalogService";
import { TauriBridge } from "../TauriBridge";

afterEach(() => clearMocks());

describe("CatalogService", () => {
  it("sends snake_case argument keys", async () => {
    const calls = IpcRecorder.start();
    const catalog = new CatalogService();
    await catalog.listProjects(false);
    await catalog.listTags();
    await catalog.createProject("Ops");
    await catalog.createTag("x");
    expect(calls).toEqual([
      ["list_projects", { include_archived: false }],
      ["list_tags", {}],
      ["create_project", { name: "Ops" }],
      ["create_tag", { name: "x" }],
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
