import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { SpanInput } from "../types/generated/SpanInput";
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
}
