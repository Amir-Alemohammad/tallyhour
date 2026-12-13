import { get, writable, type Readable } from "svelte/store";
import { DEFAULT_EXPORT_OPTIONS, DEFAULT_FORMAT, DEFAULT_KIND } from "../constants/export";
import { MESSAGES } from "../constants/messages";
import type { ExportApi } from "../types/api";
import type { ExportFormat } from "../types/generated/ExportFormat";
import type { ExportOptionKey } from "../types/generated/ExportOptionKey";
import type { ExportOptions } from "../types/generated/ExportOptions";
import type { ExportPreview } from "../types/generated/ExportPreview";
import type { ExportRequest } from "../types/generated/ExportRequest";
import type { ReportKind } from "../types/generated/ReportKind";
import type { ReportScope } from "../types/reports";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The export dialog: its choices (kept for the session), the live preview and the save. */
export class ExportStore {
  private readonly openState = writable(false);
  private readonly formatState = writable<ExportFormat>(DEFAULT_FORMAT);
  private readonly kindState = writable<ReportKind>(DEFAULT_KIND);
  private readonly optionsState = writable<ExportOptions>({ ...DEFAULT_EXPORT_OPTIONS });
  private readonly previewState = writable<ExportPreview | null>(null);
  private readonly savingState = writable(false);
  private readonly errors: ErrorReporter;
  private requestCount = 0;

  readonly open: Readable<boolean> = { subscribe: this.openState.subscribe };
  readonly format: Readable<ExportFormat> = { subscribe: this.formatState.subscribe };
  readonly kind: Readable<ReportKind> = { subscribe: this.kindState.subscribe };
  readonly options: Readable<ExportOptions> = { subscribe: this.optionsState.subscribe };
  readonly preview: Readable<ExportPreview | null> = { subscribe: this.previewState.subscribe };
  readonly saving: Readable<boolean> = { subscribe: this.savingState.subscribe };

  constructor(
    private readonly api: ExportApi,
    private readonly scope: () => ReportScope | null,
    private readonly toasts: ToastStore,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async show(): Promise<void> {
    if (this.scope() === null) return;
    this.openState.set(true);
    this.previewState.set(null);
    await this.refresh();
  }

  hide(): void {
    this.openState.set(false);
  }

  setFormat(format: ExportFormat): Promise<void> {
    this.formatState.set(format);
    return this.refreshIfOpen();
  }

  setKind(kind: ReportKind): Promise<void> {
    this.kindState.set(kind);
    return this.refreshIfOpen();
  }

  toggle(key: ExportOptionKey): Promise<void> {
    this.optionsState.update((options) => ({ ...options, [key]: !options[key] }));
    return this.refreshIfOpen();
  }

  async save(): Promise<void> {
    if (get(this.savingState)) return;
    const request = this.request();
    if (request === null) return;
    this.savingState.set(true);
    try {
      const saved = await this.errors.run(() => this.api.save(request));
      if (saved === null) return;
      this.toasts.show(MESSAGES.exportSaved(saved.file_name));
      this.hide();
    } finally {
      this.savingState.set(false);
    }
  }

  private refreshIfOpen(): Promise<void> {
    return get(this.openState) ? this.refresh() : Promise.resolve();
  }

  private request(): ExportRequest | null {
    const scope = this.scope();
    if (scope === null) return null;
    return {
      ...scope,
      format: get(this.formatState),
      kind: get(this.kindState),
      options: get(this.optionsState),
    };
  }

  /** Latest wins: an answer is applied only if no later refresh has started. */
  private async refresh(): Promise<void> {
    const request = this.request();
    if (request === null) return;
    const id = ++this.requestCount;
    await this.errors.run(async () => {
      try {
        const preview = await this.api.preview(request);
        if (id === this.requestCount) this.previewState.set(preview);
      } catch (failure) {
        if (id !== this.requestCount) return;
        this.previewState.set(null);
        throw failure;
      }
    });
  }
}
