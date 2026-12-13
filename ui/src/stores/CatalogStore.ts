import { writable, type Readable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import { ErrorReporter } from "../services/ErrorReporter";
import type { CatalogApi } from "../types/api";
import type { ProjectView } from "../types/generated/ProjectView";
import type { TagView } from "../types/generated/TagView";
import type { ToastStore } from "./ToastStore";

export class CatalogStore {
  private readonly projectList = writable<ProjectView[]>([]);
  private readonly tagList = writable<TagView[]>([]);
  private readonly errors: ErrorReporter;

  /** Every project, archived ones included; views filter them. */
  readonly projects: Readable<ProjectView[]> = { subscribe: this.projectList.subscribe };
  readonly tags: Readable<TagView[]> = { subscribe: this.tagList.subscribe };

  constructor(
    private readonly api: CatalogApi,
    private readonly toasts: ToastStore,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    await this.errors.run(() => Promise.all([this.loadProjects(), this.loadTags()]));
  }

  createProject(name: string): Promise<ProjectView | null> {
    return this.errors.run(async () => {
      const project = await this.api.createProject(name);
      this.toasts.show(MESSAGES.projectCreated(project.name));
      await this.loadProjects();
      return project;
    });
  }

  createTag(name: string): Promise<TagView | null> {
    return this.errors.run(async () => {
      const tag = await this.api.createTag(name);
      await this.loadTags();
      return tag;
    });
  }

  private async loadProjects(): Promise<void> {
    this.projectList.set(await this.api.listProjects(true));
  }

  private async loadTags(): Promise<void> {
    this.tagList.set(await this.api.listTags());
  }
}
