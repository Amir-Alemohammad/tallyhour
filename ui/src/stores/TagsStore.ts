import { writable, type Readable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import { ErrorReporter } from "./ErrorReporter";
import type { TagsApi } from "../types/api";
import type { TagRowView } from "../types/generated/TagRowView";
import type { CatalogStore } from "./CatalogStore";
import type { ToastStore } from "./ToastStore";

export class TagsStore {
  private readonly rowList = writable<TagRowView[]>([]);
  private readonly errors: ErrorReporter;
  private current: TagRowView[] = [];

  readonly rows: Readable<TagRowView[]> = { subscribe: this.rowList.subscribe };

  constructor(
    private readonly api: TagsApi,
    private readonly catalog: CatalogStore,
    private readonly toasts: ToastStore,
    private readonly onchange: () => void,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    await this.errors.run(async () => {
      this.current = await this.api.listRows();
      this.rowList.set(this.current);
    });
  }

  async add(name: string): Promise<boolean> {
    const tag = await this.catalog.createTag(name);
    if (tag === null) return false;
    const existed = this.current.some((row) => row.id === tag.id);
    this.toasts.show(existed ? MESSAGES.tagExists(tag.name) : MESSAGES.tagAdded);
    await this.load();
    return true;
  }

  /** `onchange` reloads the catalog, so this does not. */
  async remove(row: TagRowView): Promise<void> {
    const done = await this.errors.run(async () => {
      await this.api.remove(row.id);
      return true;
    });
    if (!done) return;
    this.toasts.show(MESSAGES.tagDeleted);
    await this.load();
    this.onchange();
  }
}
