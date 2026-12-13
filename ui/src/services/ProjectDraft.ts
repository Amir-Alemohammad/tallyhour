import type { ProjectInput } from "../types/generated/ProjectInput";
import type { ProjectRowView } from "../types/generated/ProjectRowView";
import type { ProjectDraftState } from "../types/projects";

/** Builds the project dialog's form state and turns it into the command input. */
export class ProjectDraft {
  static blank(nextColor: string): ProjectDraftState {
    return { id: null, name: "", color: nextColor, billable_default: true, estimate: "0" };
  }

  static fromRow(row: ProjectRowView): ProjectDraftState {
    return {
      id: row.id,
      name: row.name,
      color: row.color,
      billable_default: row.billable_default,
      estimate: String(row.estimate_hours ?? 0),
    };
  }

  static input(state: ProjectDraftState): ProjectInput {
    return {
      name: state.name,
      color: state.color,
      billable_default: state.billable_default,
      estimate_hours: state.estimate,
    };
  }
}
