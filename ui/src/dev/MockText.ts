import { MOCK_REPORT_TEXT } from "../constants/mock";
import { MINUTES_PER_HOUR, MONTH_SHORT } from "../constants/time";
import type { DurationKpi } from "../types/generated/DurationKpi";

/** Small text rules the report mock shares. Sanctioned duplicate (ruling F12) of `DisplayText`. */
export class MockText {
  /** `1 entry`, `71 entries`. */
  static entries(count: number): string {
    const noun = count === 1 ? MOCK_REPORT_TEXT.entrySingular : MOCK_REPORT_TEXT.entryPlural;
    return `${count} ${noun}`;
  }

  /** `Nov 3`. */
  static day(date: Date): string {
    return `${MONTH_SHORT[date.getMonth()]} ${date.getDate()}`;
  }

  /** `1,234` for a whole number. */
  static grouped(digits: string): string {
    return digits.replace(/\B(?=(\d{3})+$)/g, ",");
  }

  /** Whole minutes as the tile value: grouped hours, minutes unless they are `00`. */
  static duration(minutes: number, sign: string): DurationKpi {
    const total = Math.abs(minutes);
    const rest = total % MINUTES_PER_HOUR;
    return {
      sign,
      hours: MockText.grouped(String(Math.floor(total / MINUTES_PER_HOUR))),
      minutes: rest === 0 ? null : String(rest).padStart(2, "0"),
    };
  }
}
