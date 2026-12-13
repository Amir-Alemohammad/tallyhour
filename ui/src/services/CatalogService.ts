import { COMMANDS } from "../constants/commands";
import type { CatalogApi } from "../types/api";
import type { ProjectView } from "../types/generated/ProjectView";
import type { TagView } from "../types/generated/TagView";
import { TauriBridge } from "./TauriBridge";

export class CatalogService implements CatalogApi {
  listProjects(includeArchived: boolean): Promise<ProjectView[]> {
    return TauriBridge.invoke(COMMANDS.listProjects, { include_archived: includeArchived });
  }
  listTags(): Promise<TagView[]> {
    return TauriBridge.invoke(COMMANDS.listTags);
  }
  createProject(name: string): Promise<ProjectView> {
    return TauriBridge.invoke(COMMANDS.createProject, { name });
  }
  createTag(name: string): Promise<TagView> {
    return TauriBridge.invoke(COMMANDS.createTag, { name });
  }
}
