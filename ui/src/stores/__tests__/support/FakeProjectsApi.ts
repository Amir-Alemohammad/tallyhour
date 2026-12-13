import { vi } from "vitest";
import { MOCK_PROJECT_PALETTE } from "../../../constants/mock";
import type { ProjectsApi } from "../../../types/api";
import type { ProjectRowView } from "../../../types/generated/ProjectRowView";
import type { ProjectsPage } from "../../../types/generated/ProjectsPage";
import type { ProjectView } from "../../../types/generated/ProjectView";

export class FakeProjectsApi implements ProjectsApi {
  getPage = vi.fn<ProjectsApi["getPage"]>().mockResolvedValue(FakeProjectsApi.page());
  add = vi.fn<ProjectsApi["add"]>().mockResolvedValue(FakeProjectsApi.view());
  edit = vi.fn<ProjectsApi["edit"]>().mockResolvedValue(FakeProjectsApi.view());
  setArchived = vi.fn<ProjectsApi["setArchived"]>().mockResolvedValue(FakeProjectsApi.view());
  remove = vi.fn<ProjectsApi["remove"]>().mockResolvedValue(undefined);

  static row(patch: Partial<ProjectRowView> = {}): ProjectRowView {
    return {
      id: 1,
      name: "Platform API",
      color: "#4C8DFF",
      billable_default: true,
      archived: false,
      estimate_hours: 400,
      month_minutes: 60,
      month_label: "1:00",
      estimate_percent: 37,
      estimate_label: "151 of 400 h, all time",
      ...patch,
    };
  }

  static page(rows: ProjectRowView[] = [FakeProjectsApi.row()]): ProjectsPage {
    return { rows, palette: [...MOCK_PROJECT_PALETTE], next_color: "#F28C38" };
  }

  private static view(): ProjectView {
    return {
      id: 1,
      name: "Platform API",
      color: "#4C8DFF",
      billable_default: true,
      archived: false,
    };
  }
}
