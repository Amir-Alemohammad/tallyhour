import { get, writable, type Readable, type Writable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import { DEFAULT_FROM, DEFAULT_TO, EMPTY_DRAFT, RECENT_DAYS_STEP } from "../constants/tracker";
import { AppClock } from "../services/AppClock";
import { DateText } from "../services/DateText";
import { EntryForm } from "../services/EntryForm";
import { TimeText } from "../services/TimeText";
import type { TrackerApi } from "../types/api";
import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { ProjectView } from "../types/generated/ProjectView";
import type { RecentEntries } from "../types/generated/RecentEntries";
import type { SpanInput } from "../types/generated/SpanInput";
import type { EntryFormState, EntryMode } from "../types/tracker";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

export class TrackerStore {
  private readonly runningEntry = writable<EntryView | null>(null);
  private readonly draftFields = writable<EntryFields>({ ...EMPTY_DRAFT });
  private readonly entryMode = writable<EntryMode>("timer");
  private readonly manualSpan: Writable<SpanInput>;
  private readonly recentEntries = writable<RecentEntries | null>(null);
  private readonly week = writable(0);
  private readonly editedEntry = writable<EntryView | null>(null);
  private readonly addedEntry = writable<EntryFormState | null>(null);
  private readonly errors: ErrorReporter;
  private dayCount = RECENT_DAYS_STEP;
  private busy = false;

  readonly running: Readable<EntryView | null> = { subscribe: this.runningEntry.subscribe };
  readonly draft: Readable<EntryFields> = { subscribe: this.draftFields.subscribe };
  readonly mode: Readable<EntryMode> = { subscribe: this.entryMode.subscribe };
  readonly manual: Readable<SpanInput>;
  readonly recent: Readable<RecentEntries | null> = { subscribe: this.recentEntries.subscribe };
  readonly weekSeconds: Readable<number> = { subscribe: this.week.subscribe };
  readonly editing: Readable<EntryView | null> = { subscribe: this.editedEntry.subscribe };
  readonly adding: Readable<EntryFormState | null> = { subscribe: this.addedEntry.subscribe };

  constructor(
    private readonly api: TrackerApi,
    private readonly toasts: ToastStore,
    private readonly onchange: () => void = () => {},
    private readonly clock: () => Date = () => AppClock.current().today(),
  ) {
    this.errors = new ErrorReporter(toasts);
    this.manualSpan = writable({
      date: DateText.iso(this.clock()),
      from: DEFAULT_FROM,
      to: DEFAULT_TO,
    });
    this.manual = { subscribe: this.manualSpan.subscribe };
  }

  /** Puts the manual entry's date back on today's date in the current work zone. */
  resetManualDate(): void {
    this.manualSpan.update((span) => ({ ...span, date: DateText.iso(this.clock()) }));
  }

  async load(): Promise<void> {
    await this.errors.run(async () => {
      const running = await this.api.getRunning();
      const wasRunning = get(this.runningEntry) !== null;
      this.runningEntry.set(running);
      if (running) this.draftFields.set(EntryForm.fieldsOf(running));
      else if (wasRunning) this.clearDescription();
      await this.fetchRecent();
    });
  }

  // Draft edits

  setDescription(description: string): Promise<void> {
    return this.editDraft((draft) => ({ ...draft, description }));
  }

  setProject(project: ProjectView | null): Promise<void> {
    return this.editDraft((draft) => ({
      ...draft,
      project_id: project?.id ?? null,
      billable: EntryForm.billableFor(project, draft.billable),
    }));
  }

  toggleTag(id: number): Promise<void> {
    return this.editDraft((draft) => ({
      ...draft,
      tag_ids: EntryForm.toggleTag(draft.tag_ids, id),
    }));
  }

  toggleBillable(): Promise<void> {
    return this.editDraft((draft) => ({ ...draft, billable: !draft.billable }));
  }

  // Timer actions

  async start(): Promise<void> {
    if (this.busy || get(this.runningEntry) !== null) return;
    this.busy = true;
    try {
      const started = await this.errors.run(() => this.api.startTimer(get(this.draftFields)));
      if (started) {
        this.runningEntry.set(started);
        this.onchange();
      }
    } finally {
      this.busy = false;
    }
  }

  async stop(): Promise<void> {
    await this.errors.run(async () => {
      const saved = await this.api.stopTimer();
      this.runningEntry.set(null);
      if (saved) this.toasts.show(MESSAGES.saved(saved.duration_label, saved.project_name));
      this.clearDescription();
      await this.refresh();
      this.onchange();
    });
  }

  async discard(): Promise<void> {
    await this.errors.run(async () => {
      await this.api.discardTimer();
      this.runningEntry.set(null);
      this.toasts.show(MESSAGES.runningDiscarded);
      this.onchange();
    });
  }

  async continueEntry(entry: EntryView): Promise<void> {
    await this.errors.run(async () => {
      this.runningEntry.set(await this.api.continueEntry(entry.id));
      this.draftFields.set(EntryForm.fieldsOf(entry));
      this.entryMode.set("timer");
      this.toasts.show(MESSAGES.timerStarted);
      await this.refresh();
      this.onchange();
    });
  }

  // Manual mode

  setMode(mode: EntryMode): void {
    this.entryMode.set(mode);
  }

  setManual(patch: Partial<SpanInput>): void {
    this.manualSpan.update((span) => ({ ...span, ...patch }));
  }

  async addManual(): Promise<void> {
    const span = get(this.manualSpan);
    if (!TimeText.isValid(span.from) || !TimeText.isValid(span.to)) {
      this.toasts.show(MESSAGES.checkTimes);
      return;
    }
    if (this.busy) return;
    this.busy = true;
    try {
      await this.errors.run(async () => {
        const added = await this.api.createEntry(get(this.draftFields), span);
        this.toasts.show(MESSAGES.added(added.duration_label));
        this.clearDescription();
        await this.refresh();
        this.onchange();
      });
    } finally {
      this.busy = false;
    }
  }

  // Recent list and editing

  async showMore(): Promise<void> {
    if (get(this.recentEntries)?.has_more === false) return;
    this.dayCount += RECENT_DAYS_STEP;
    await this.refresh();
  }

  async refresh(): Promise<void> {
    await this.errors.run(() => this.fetchRecent());
  }

  openEdit(entry: EntryView): void {
    this.addedEntry.set(null);
    this.editedEntry.set(entry);
  }

  openAdd(form: EntryFormState): void {
    this.editedEntry.set(null);
    this.addedEntry.set(form);
  }

  closeEdit(): void {
    this.editedEntry.set(null);
    this.addedEntry.set(null);
  }

  async saveEdit(
    id: number | null,
    fields: EntryFields,
    span: SpanInput,
    spanChanged: boolean,
  ): Promise<void> {
    await this.errors.run(async () => {
      if (id === null) {
        await this.api.createEntry(fields, span);
        this.toasts.show(MESSAGES.entryAdded);
      } else {
        await this.api.updateEntry(id, fields, spanChanged ? span : null);
        this.toasts.show(MESSAGES.entryUpdated);
      }
      this.closeEdit();
      await this.refresh();
      this.onchange();
    });
  }

  async deleteEntry(entry: EntryView): Promise<void> {
    await this.errors.run(async () => {
      const deleted = await this.api.deleteEntry(entry.id);
      this.closeEdit();
      this.toasts.show(MESSAGES.entryDeleted, {
        label: MESSAGES.undo,
        run: () => void this.restore(deleted),
      });
      await this.refresh();
      this.onchange();
    });
  }

  private async restore(deleted: EntryView): Promise<void> {
    await this.errors.run(async () => {
      const end = deleted.end_utc_ms ?? deleted.start_utc_ms;
      await this.api.restoreEntry(EntryForm.fieldsOf(deleted), deleted.start_utc_ms, end);
      await this.refresh();
      this.onchange();
    });
  }

  private async editDraft(change: (draft: EntryFields) => EntryFields): Promise<void> {
    this.draftFields.update(change);
    if (get(this.runningEntry) === null) return;
    await this.errors.run(async () => {
      const updated = await this.api.updateRunning(get(this.draftFields));
      if (updated) {
        this.runningEntry.set(updated);
        this.onchange();
      }
    });
  }

  private clearDescription(): void {
    this.draftFields.update((draft) => ({ ...draft, description: "" }));
  }

  private async fetchRecent(): Promise<void> {
    const [recent, week] = await Promise.all([
      this.api.listRecent(this.dayCount),
      this.api.weekTotal(),
    ]);
    this.dayCount = recent.day_count;
    this.recentEntries.set(recent);
    this.week.set(week.seconds);
  }
}
