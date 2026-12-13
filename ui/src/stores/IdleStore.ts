import { derived, get, writable, type Readable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import { IdleCopy } from "../services/IdleCopy";
import type { IdleApi } from "../types/api";
import type { EntryView } from "../types/generated/EntryView";
import type { IdleChoice } from "../types/generated/IdleChoice";
import type { IdlePromptView } from "../types/generated/IdlePromptView";
import type { IdleState } from "../types/idle";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The "You were away" prompt: what is open, and what each answer does. */
export class IdleStore {
  private readonly state = writable<IdleState | null>(null);
  private readonly errors: ErrorReporter;
  /** An answer is on its way to the backend. */
  private answering = false;
  /** Counts answers sent and returned, so a read of the pending prompt that overlapped one is dropped. */
  private answerMarks = 0;
  /** Counts prompts shown, so a read begun before a newer prompt arrived cannot close it. */
  private shown = 0;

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

  /**
   * Matches the dialog to the backend's pending prompt: shows it, replaces a dialog that shows
   * another one, or closes a dialog whose prompt is gone. A preview, a failed read, or a read
   * that overlapped an answer or a newer prompt changes nothing.
   */
  async load(): Promise<void> {
    const mark = this.answerMarks;
    const shown = this.shown;
    const read = await this.errors.run(async () => ({ pending: await this.api.pending() }));
    if (read === null || this.answering || mark !== this.answerMarks || shown !== this.shown) {
      return;
    }
    this.match(read.pending);
  }

  show(prompt: IdlePromptView): void {
    this.shown += 1;
    this.open({ prompt, preview: false });
  }

  preview(prompt: IdlePromptView): void {
    this.open({ prompt, preview: true });
  }

  /** Sends the answer; when it fails, the prompt the backend still holds shows again. */
  async resolve(choice: IdleChoice): Promise<void> {
    const open = get(this.state);
    if (!open) return;
    this.open(null);
    if (open.preview) return;
    const answered = await this.answer(open.prompt, choice);
    if (!answered) await this.load();
    this.onresolved();
  }

  /** True when the backend carried the answer out. */
  private async answer(prompt: IdlePromptView, choice: IdleChoice): Promise<boolean> {
    this.answering = true;
    this.answerMarks += 1;
    try {
      const done = await this.errors.run(async () => {
        const entry = await this.api.resolve(prompt.prompt_id, choice);
        this.announce(choice, prompt, entry);
        return true;
      });
      return done === true;
    } finally {
      this.answering = false;
      this.answerMarks += 1;
    }
  }

  private match(pending: IdlePromptView | null): void {
    const open = get(this.state);
    if (open?.preview) return;
    if (pending === null) this.open(null);
    else if (open?.prompt.prompt_id !== pending.prompt_id) this.show(pending);
  }

  private announce(choice: IdleChoice, prompt: IdlePromptView, entry: EntryView | null): void {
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
    this.state.set(next);
  }
}
