import { get, writable, type Readable } from "svelte/store";
import { DEFAULT_PRESET } from "../constants/reports";
import type { ReportsApi } from "../types/api";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { PresetView } from "../types/generated/PresetView";
import type { PresetChoice, ShiftDirection } from "../types/reports";
import { ErrorReporter } from "./ErrorReporter";
import type { ToastStore } from "./ToastStore";

/** The period Reports looks at; it survives leaving the screen, not an app restart. */
export class ReportPeriodStore {
  private readonly periodState = writable<PeriodInput | null>(null);
  private readonly presetState = writable<PresetChoice>(DEFAULT_PRESET);
  private readonly presetList = writable<PresetView[]>([]);
  private readonly errors: ErrorReporter;
  /** Shifts run one after another, so each starts from the period the last one produced. */
  /** Bumped by every explicit choice, so a shift still in flight can tell it is stale. */
  private choiceCount = 0;
  private shiftQueue: Promise<unknown> = Promise.resolve();

  readonly period: Readable<PeriodInput | null> = { subscribe: this.periodState.subscribe };
  readonly preset: Readable<PresetChoice> = { subscribe: this.presetState.subscribe };
  readonly presets: Readable<PresetView[]> = { subscribe: this.presetList.subscribe };

  constructor(
    private readonly api: ReportsApi,
    toasts: ToastStore,
  ) {
    this.errors = new ErrorReporter(toasts);
  }

  async load(): Promise<void> {
    const presets = await this.errors.run(() => this.api.presets());
    if (presets === null) return;
    this.presetList.set(presets);
    if (get(this.periodState) !== null) return;
    const initial = presets.find((preset) => preset.kind === DEFAULT_PRESET);
    if (initial) this.periodState.set({ start: initial.period.start, end: initial.period.end });
  }

  choose(period: PeriodInput, preset: PresetChoice): void {
    this.choiceCount++;
    this.apply(period, preset);
  }

  private apply(period: PeriodInput, preset: PresetChoice): void {
    this.periodState.set(period);
    this.presetState.set(preset);
  }

  shift(direction: ShiftDirection): Promise<boolean> {
    const result = this.shiftQueue.then(() => this.shiftNow(direction));
    this.shiftQueue = result;
    return result;
  }

  private async shiftNow(direction: ShiftDirection): Promise<boolean> {
    const current = get(this.periodState);
    if (current === null) return false;
    const choice = this.choiceCount;
    const shifted = await this.errors.run(() => this.api.shiftPeriod(current, direction));
    if (shifted === null || choice !== this.choiceCount) return false;
    this.apply({ start: shifted.start, end: shifted.end }, "custom");
    return true;
  }
}
