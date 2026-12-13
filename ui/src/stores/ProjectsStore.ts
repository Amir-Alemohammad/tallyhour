import { writable, type Readable } from "svelte/store";
import { PROJECT_INLINE_ERROR_CODES } from "../constants/errors";
import { MESSAGES } from "../constants/messages";
import { ErrorReporter } from "./ErrorReporter";
import type { ProjectsApi } from "../types/api";
import type { ProjectInput } from "../types/generated/ProjectInput";
import type { ProjectRowView } from "../types/generated/ProjectRowView";
import type { ProjectsPage } from "../types/generated/ProjectsPage";
import type { ProjectSaveOutcome } from "../types/projects";
import type { ToastStore } from "./ToastStore";

export class ProjectsStore {
  private readonly pageState = writable<ProjectsPage>({ rows: [], palette: [], next_color: "" });
  private readonly archivedFlag = writable(false);
  private readonly errors: ErrorReporter;
  private includeArchived = false;
  private requestCount = 0;

  readonly page: Readable<ProjectsPage> = { subscribe: this.pageState.subscribe };
  readonly showArchived: Readable<boolean> = { subscribe: this.archivedFlag.subscribe };

  constructor(
    private readonly api: ProjectsApi,
    private readonly toasts: ToastStore,
    private readonly onchange: () => void,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    const request = ++this.requestCount;
    await this.errors.run(async () => {
      const page = await this.api.getPage(this.includeArchived);
      if (request === this.requestCount) this.pageState.set(page);
    });
  }

  async setShowArchived(on: boolean): Promise<void> {
    this.includeArchived = on;
    this.archivedFlag.set(on);
    await this.load();
  }

  async save(id: number | null, input: ProjectInput): Promise<ProjectSaveOutcome> {
    const inline: { message: string | null } = { message: null };
    const saved = await this.errors.attempt(
      () => (id === null ? this.api.add(input) : this.api.edit(id, input)),
      PROJECT_INLINE_ERROR_CODES,
      (message) => (inline.message = message),
    );
    if (saved === null) {
      return inline.message === null
        ? { kind: "failed" }
        : { kind: "inline", message: inline.message };
    }
    await this.finish(id === null ? MESSAGES.projectAdded : MESSAGES.projectSaved);
    return { kind: "saved" };
  }

  async toggleArchived(row: ProjectRowView): Promise<void> {
    const archived = !row.archived;
    const changed = await this.errors.run(() => this.api.setArchived(row.id, archived));
    if (changed) await this.finish(archived ? MESSAGES.projectArchived : MESSAGES.projectRestored);
  }

  async remove(row: ProjectRowView): Promise<void> {
    const done = await this.errors.run(async () => {
      await this.api.remove(row.id);
      return true;
    });
    if (done) await this.finish(MESSAGES.projectDeleted);
  }

  private async finish(message: string): Promise<void> {
    this.toasts.show(message);
    await this.load();
    this.onchange();
  }
}
