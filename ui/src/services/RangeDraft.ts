import { RANGE_TEXT } from "../constants/reports";
import { MS_PER_DAY } from "../constants/time";
import type { CellMark } from "../types/calendar";
import type { PeriodInput } from "../types/generated/PeriodInput";
import type { PresetView } from "../types/generated/PresetView";
import type { PresetChoice } from "../types/reports";
import { AppClock } from "./AppClock";
import { CalendarMonth } from "./CalendarMonth";
import { DateText } from "./DateText";

/** The range being edited in the picker; every change returns a new draft. */
export class RangeDraft {
  private constructor(
    private readonly start: string,
    /** `null` while the second click of a custom range is still to come. */
    private readonly end: string | null,
    readonly preset: PresetChoice,
    /** The left month in view, as a `CalendarMonth.monthIndex`. */
    readonly view: number,
  ) {}

  static open(period: PeriodInput, preset: PresetChoice): RangeDraft {
    return new RangeDraft(period.start, period.end, preset, RangeDraft.viewOf(period.start));
  }

  pickDay(iso: string): RangeDraft {
    if (this.end !== null) return new RangeDraft(iso, null, "custom", this.view);
    const [start, end] = iso < this.start ? [iso, this.start] : [this.start, iso];
    return new RangeDraft(start, end, "custom", this.view);
  }

  choosePreset(preset: PresetView): RangeDraft {
    const { start, end } = preset.period;
    return new RangeDraft(start, end, preset.kind, RangeDraft.viewOf(start));
  }

  chooseCustom(): RangeDraft {
    return new RangeDraft(this.start, this.end, "custom", this.view);
  }

  step(months: number): RangeDraft {
    return new RangeDraft(this.start, this.end, this.preset, this.view + months);
  }

  get fromLabel(): string {
    return RangeDraft.label(this.start);
  }

  get toLabel(): string {
    return this.end === null ? RANGE_TEXT.openEnd : RangeDraft.label(this.end);
  }

  get hint(): string {
    if (this.end === null) return RANGE_TEXT.pickEnd;
    const days = RangeDraft.daysBetween(this.start, this.end) + 1;
    return days === 1 ? RANGE_TEXT.oneDay : RANGE_TEXT.days(days);
  }

  mark(iso: string): CellMark {
    if (iso === this.start || iso === this.end) return "selected";
    const inside = this.end !== null && iso > this.start && iso < this.end;
    return inside ? "inside" : "none";
  }

  /** An open end means a single day. */
  result(): { period: PeriodInput; preset: PresetChoice } {
    return { period: { start: this.start, end: this.end ?? this.start }, preset: this.preset };
  }

  private static viewOf(iso: string): number {
    return CalendarMonth.monthIndex(DateText.parse(iso) ?? AppClock.current().today());
  }

  private static label(iso: string): string {
    const date = DateText.parse(iso);
    return date ? DateText.full(date) : iso;
  }

  /** Whole days from UTC midnights, so a DST change never makes 29.96 days. */
  private static daysBetween(from: string, to: string): number {
    return Math.round((RangeDraft.utc(to) - RangeDraft.utc(from)) / MS_PER_DAY);
  }

  private static utc(iso: string): number {
    const [year, month, day] = iso.split("-").map(Number);
    return Date.UTC(year, month - 1, day);
  }
}
