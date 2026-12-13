import { NO_PROJECT_LABEL } from "../constants/tracker";
import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { HourSlotView } from "../types/generated/HourSlotView";
import type { ProjectView } from "../types/generated/ProjectView";
import type { SpanInput } from "../types/generated/SpanInput";
import type { PickerItem } from "../types/picker";
import type { EntryFormState } from "../types/tracker";

/** Maps between entry views, the dialog's form state and the IPC payloads. */
export class EntryForm {
  static fieldsOf(view: EntryView): EntryFields {
    return {
      description: view.description,
      project_id: view.project_id,
      tag_ids: [...view.tag_ids],
      billable: view.billable,
    };
  }

  static fromEntry(view: EntryView): EntryFormState {
    return {
      description: view.description,
      projectId: view.project_id,
      tagIds: [...view.tag_ids],
      billable: view.billable,
      date: view.date,
      from: view.from,
      to: view.to ?? view.from,
    };
  }

  static blank(
    date: string,
    from: string,
    to: string,
    projectId: number | null,
    billable: boolean,
  ): EntryFormState {
    return { description: "", projectId, tagIds: [], billable, date, from, to };
  }

  /** The add dialog for an empty calendar hour: the tracker's project, that day and hour. */
  static forSlot(
    date: string,
    slot: HourSlotView,
    draft: EntryFields,
    projects: ProjectView[],
  ): EntryFormState {
    const project = projects.find((p) => p.id === draft.project_id) ?? null;
    const billable = EntryForm.billableFor(project, draft.billable);
    return EntryForm.blank(date, slot.from, slot.to, draft.project_id, billable);
  }

  static fields(state: EntryFormState): EntryFields {
    return {
      description: state.description,
      project_id: state.projectId,
      tag_ids: [...state.tagIds],
      billable: state.billable,
    };
  }

  static span(state: EntryFormState): SpanInput {
    return { date: state.date, from: state.from, to: state.to };
  }

  /** Times are sent only when changed, so a span the dialog cannot express (over 24 h) survives. */
  static spanChanged(state: EntryFormState, original: EntryView | null): boolean {
    if (original === null) return true;
    return state.date !== original.date || state.from !== original.from || state.to !== original.to;
  }

  /** A new tag list with `id` added, or removed when it was already there. */
  static toggleTag(tagIds: number[], id: number): number[] {
    return tagIds.includes(id) ? tagIds.filter((tagId) => tagId !== id) : [...tagIds, id];
  }

  /** Picks a project; a real project also sets billable to its default. */
  static withProject(
    state: EntryFormState,
    id: number | null,
    projects: ProjectView[],
  ): EntryFormState {
    const project = projects.find((p) => p.id === id) ?? null;
    return { ...state, projectId: id, billable: EntryForm.billableFor(project, state.billable) };
  }

  /** A real project sets billable to its default; no project keeps the current value. */
  static billableFor(project: ProjectView | null, current: boolean): boolean {
    return project ? project.billable_default : current;
  }

  /** `No project`, then active projects plus the entry's own project even when archived. */
  static projectItems(
    projects: ProjectView[],
    currentId: number | null,
  ): PickerItem<number | null>[] {
    const choices = projects.filter((p) => !p.archived || p.id === currentId);
    return [
      { value: null, label: NO_PROJECT_LABEL, muted: true },
      ...choices.map((p, index) => ({
        value: p.id,
        label: p.name,
        color: p.color,
        separator: index === 0,
      })),
    ];
  }
}
