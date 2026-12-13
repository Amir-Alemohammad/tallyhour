import { derived, writable, type Readable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import { IdleCopy } from "../services/IdleCopy";
import type { IdleApi } from "../types/api";
import type { IdleChoice } from "../types/generated/IdleChoice";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import type { IdleState } from "../types/idle";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The "You were away" prompt: what is open, and what each answer does. */
export class IdleStore {
  private readonly state = writable<IdleState | null>(null);
  private readonly errors: ErrorReporter;
  private current: IdleState | null = null;

  readonly prompt: Readable<IdlePromptView | null> = derived(
    this.state,
    (open) => open?.prompt ?? null,
  );

  constructor(
    private readonly api: IdleApi,
    private readonly toasts: ToastStore,
    private readonly onresolved: () => void,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    const pending = await this.errors.run(() => this.api.pending());
    if (pending) this.show(pending);
  }

  show(prompt: IdlePromptView): void {
    this.open({ prompt, preview: false });
  }

  preview(prompt: IdlePromptView): void {
    this.open({ prompt, preview: true });
  }

  async resolve(choice: IdleChoice): Promise<void> {
    const open = this.current;
    if (!open) return;
    this.open(null);
    if (open.preview) return;
    await this.errors.run(async () => {
      const entry = await this.api.resolve(choice);
      this.announce(choice, open.prompt, entry);
    });
    this.onresolved();
  }

  private announce(
    choice: IdleChoice,
    prompt: IdlePromptView,
    entry: { duration_label: string; project_name: string } | null,
  ): void {
    if (choice === "trim") this.toasts.show(IdleCopy.removed(prompt.away_label));
    else if (choice === "stop") {
      this.toasts.show(
        entry
          ? MESSAGES.saved(entry.duration_label, entry.project_name)
          : MESSAGES.runningDiscarded,
      );
    }
  }

  private open(next: IdleState | null): void {
    this.current = next;
    this.state.set(next);
  }
}
