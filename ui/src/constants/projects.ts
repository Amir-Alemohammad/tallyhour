import type { ProjectsTab } from "../types/projects";

export const PROJECTS_TAB_OPTIONS: { value: ProjectsTab; label: string }[] = [
  { value: "projects", label: "Projects" },
  { value: "tags", label: "Tags" },
];

export const PROJECT_COLUMNS = [
  { label: "Name", width: "30%", align: "left" },
  { label: "This month", width: "13%", align: "right" },
  { label: "Estimate", width: "21%", align: "left" },
  { label: "Billable", width: "10%", align: "left" },
  { label: "Actions", width: "26%", align: "right" },
] as const;

class ProjectsCopy {
  readonly noProjects = "No projects yet. Create one with + New project.";
  readonly noTags = "No tags yet.";
  readonly noEstimate = "No estimate";
  readonly archivedTag = "archived";
  readonly yes = "Yes";
  readonly no = "No";
  readonly edit = "Edit";
  readonly archive = "Archive";
  readonly restore = "Restore";
  readonly newProjectTitle = "New project";
  readonly editProjectTitle = "Edit project";
}

export const PROJECTS_COPY = new ProjectsCopy();
