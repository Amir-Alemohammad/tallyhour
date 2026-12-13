import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";

export class EntryForm {
  static fieldsOf(view: EntryView): EntryFields {
    return {
      description: view.description,
      project_id: view.project_id,
      tag_ids: [...view.tag_ids],
      billable: view.billable,
    };
  }
}
