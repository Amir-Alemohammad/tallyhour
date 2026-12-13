import { get, writable, type Readable } from "svelte/store";
import { MESSAGES } from "../constants/messages";
import { DEFAULT_FROM, DEFAULT_TO, EMPTY_DRAFT, RECENT_DAYS_STEP } from "../constants/tracker";
import { DateText } from "../services/DateText";
import { ErrorReporter } from "../services/ErrorReporter";
import { TimeText } from "../services/TimeText";
import type { TrackerApi } from "../types/api";
import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { ProjectView } from "../types/generated/ProjectView";
import type { RecentEntries } from "../types/generated/RecentEntries";
import type { SpanInput } from "../types/generated/SpanInput";
import type { EntryMode } from "../types/tracker";
import type { ToastStore } from "./ToastStore";

export class TrackerStore {
  private readonly runningEntry = writable<EntryView | null>(null);
  private readonly draftFields = writable<EntryFields>({ ...EMPTY_DRAFT });
  private readonly entryMode = writable<EntryMode>("timer");
  private readonly manualSpan: ReturnType<typeof writable<SpanInput>>;
  private readonly recentEntries = writable<RecentEntries | null>(null);
  private readonly week = writable(0);
  private readonly editedEntry = writable<EntryView | null>(null);
  private readonly errors: ErrorReporter;
  private dayCount = RECENT_DAYS_STEP;
  private busy = false;

  readonly running: Readable<EntryView | null> = { subscribe: this.runningEntry.subscribe };
  readonly draft: Readable<EntryFields> = { subscribe: this.draftFields.subscribe };
  readonly mode: Readable<EntryMode> = { subscribe: this.entryMode.subscribe };
  readonly manual: Readable<SpanInput>;
  readonly recent: Readable<RecentEntries | null> = { subscribe: this.recentEntries.subscribe };
  readonly weekMinutes: Readable<number> = { subscribe: this.week.subscribe };
  readonly editing: Readable<EntryView | null> = { subscribe: this.editedEntry.subscribe };

  constructor(
    private readonly api: TrackerApi,
    private readonly toasts: ToastStore,
    clock: () => Date = () => new Date(),
  ) {
    this.errors = new ErrorReporter(toasts);
    this.manualSpan = writable({ date: DateText.iso(clock()), from: DEFAULT_FROM, to: DEFAULT_TO });
    this.manual = { subscribe: this.manualSpan.subscribe };
  }

  async load(): Promise<void> {
    await this.errors.run(async () => {
      const running = await this.api.getRunning();
      this.runningEntry.set(running);
      if (running) this.draftFields.set(TrackerStore.fieldsOf(running));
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
      billable: project ? project.billable_default : draft.billable,
    }));
  }

  toggleTag(id: number): Promise<void> {
    return this.editDraft((draft) => ({
      ...draft,
      tag_ids: draft.tag_ids.includes(id)
        ? draft.tag_ids.filter((tagId) => tagId !== id)
        : [...draft.tag_ids, id],
    }));
  }

  toggleBillable(): Promise<void> {
    return this.editDraft((draft) => ({ ...draft, billable: !draft.billable }));
  }

  // Timer actions

  async start(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const started = await this.errors.run(() => this.api.startTimer(get(this.draftFields)));
      if (started) this.runningEntry.set(started);
    } finally {
      this.busy = false;
    }
  }

  async stop(): Promise<void> {
    await this.errors.run(async () => {
      const saved = await this.api.stopTimer();
      this.runningEntry.set(null);
      if (saved) this.toasts.show(MESSAGES.saved(saved.duration_label, saved.project_name));
      this.draftFields.update((draft) => ({ ...draft, description: "" }));
      await this.refresh();
    });
  }

  async discard(): Promise<void> {
    await this.errors.run(async () => {
      await this.api.discardTimer();
      this.runningEntry.set(null);
      this.toasts.show(MESSAGES.runningDiscarded);
    });
  }

  async continueEntry(entry: EntryView): Promise<void> {
    await this.errors.run(async () => {
      this.runningEntry.set(await this.api.continueEntry(entry.id));
      this.draftFields.set(TrackerStore.fieldsOf(entry));
      this.entryMode.set("timer");
      this.toasts.show(MESSAGES.timerStarted);
      await this.refresh();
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
    await this.errors.run(async () => {
      const added = await this.api.createEntry(get(this.draftFields), span);
      this.toasts.show(MESSAGES.added(added.duration_label));
      this.draftFields.update((draft) => ({ ...draft, description: "" }));
      await this.refresh();
    });
  }

  // Recent list and editing

  async showMore(): Promise<void> {
    this.dayCount += RECENT_DAYS_STEP;
    await this.refresh();
  }

  async refresh(): Promise<void> {
    await this.errors.run(() => this.fetchRecent());
  }

  openEdit(entry: EntryView): void {
    this.editedEntry.set(entry);
  }

  closeEdit(): void {
    this.editedEntry.set(null);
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
    });
  }

  private async restore(deleted: EntryView): Promise<void> {
    await this.errors.run(async () => {
      const end = deleted.end_utc_ms ?? deleted.start_utc_ms;
      await this.api.restoreEntry(TrackerStore.fieldsOf(deleted), deleted.start_utc_ms, end);
      await this.refresh();
    });
  }

  private async editDraft(change: (draft: EntryFields) => EntryFields): Promise<void> {
    this.draftFields.update(change);
    if (get(this.runningEntry) === null) return;
    await this.errors.run(async () => {
      const updated = await this.api.updateRunning(get(this.draftFields));
      if (updated) this.runningEntry.set(updated);
    });
  }

  private async fetchRecent(): Promise<void> {
    const [recent, week] = await Promise.all([
      this.api.listRecent(this.dayCount),
      this.api.weekTotal(),
    ]);
    this.recentEntries.set(recent);
    this.week.set(week.minutes);
  }

  private static fieldsOf(view: EntryView): EntryFields {
    return {
      description: view.description,
      project_id: view.project_id,
      tag_ids: [...view.tag_ids],
      billable: view.billable,
    };
  }
}
