import { vi } from "vitest";
import type { CatalogApi } from "../../../types/api";
import type { ProjectView } from "../../../types/generated/ProjectView";

export class FakeCatalogApi implements CatalogApi {
  listProjects = vi.fn<CatalogApi["listProjects"]>().mockResolvedValue([]);
  listTags = vi.fn<CatalogApi["listTags"]>().mockResolvedValue([]);
  createProject = vi
    .fn<CatalogApi["createProject"]>()
    .mockImplementation(async (name) => FakeCatalogApi.project({ name }));
  createTag = vi
    .fn<CatalogApi["createTag"]>()
    .mockImplementation(async (name) => ({ id: 7, name }));

  static project(patch: Partial<ProjectView> = {}): ProjectView {
    return {
      id: 1,
      name: "Platform API",
      color: "#4F8EF7",
      billable_default: true,
      archived: false,
      ...patch,
    };
  }
}
