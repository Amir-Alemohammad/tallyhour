import type { TagRowView } from "../types/generated/TagRowView";
import type { MockDb } from "./MockDb";
import { MockError } from "./MockError";
import { MockSort } from "./MockSort";

/** The Tags tab commands over the mock tables. */
export class MockTags {
  constructor(private readonly db: MockDb) {}

  rows(): TagRowView[] {
    return MockSort.byName(this.db.tags).map((tag) => ({
      id: tag.id,
      name: tag.name,
      entry_count: this.db.entries.filter((e) => e.tag_ids.includes(tag.id)).length,
    }));
  }

  /** Entries keep existing; they just lose the tag. */
  remove(id: number): null {
    if (!this.db.tags.some((t) => t.id === id)) throw MockError.notFound();
    this.db.tags = this.db.tags.filter((t) => t.id !== id);
    for (const entry of this.db.entries) {
      entry.tag_ids = entry.tag_ids.filter((tagId) => tagId !== id);
    }
    return null;
  }
}
