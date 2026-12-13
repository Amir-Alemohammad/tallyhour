import { COMMANDS } from "../constants/commands";
import type { ProjectsApi } from "../types/api";
import type { ProjectInput } from "../types/generated/ProjectInput";
import type { ProjectsPage } from "../types/generated/ProjectsPage";
import type { ProjectView } from "../types/generated/ProjectView";
import { TauriBridge } from "./TauriBridge";

export class ProjectsService implements ProjectsApi {
  getPage(includeArchived: boolean): Promise<ProjectsPage> {
    return TauriBridge.invoke(COMMANDS.getProjectsPage, { include_archived: includeArchived });
  }
  add(input: ProjectInput): Promise<ProjectView> {
    return TauriBridge.invoke(COMMANDS.addProject, { input });
  }
  edit(id: number, input: ProjectInput): Promise<ProjectView> {
    return TauriBridge.invoke(COMMANDS.editProject, { id, input });
  }
  setArchived(id: number, archived: boolean): Promise<ProjectView> {
    return TauriBridge.invoke(COMMANDS.setProjectArchived, { id, archived });
  }
  remove(id: number): Promise<void> {
    return TauriBridge.invoke(COMMANDS.deleteProject, { id });
  }
}
