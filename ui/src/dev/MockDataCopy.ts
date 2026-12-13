import { MOCK_IMPORT, MOCK_RESTORE } from "../constants/mock";
import { DateText } from "../services/DateText";
import type { FigureRow } from "../types/generated/FigureRow";
import { MockText } from "./MockText";

/**
 * The figure, count and file-name text of the import, backup and restore mocks. Sanctioned
 * Rust-authoritative duplicate (ruling F12) of `FigureFormat`, `ImportMapper` and `RestoreMapper`.
 */
export class MockDataCopy {
  static row(label: string, value: string): FigureRow {
    return { label, value };
  }

  static countRow(label: string, count: number): FigureRow {
    return MockDataCopy.row(label, MockText.grouped(String(count)));
  }

  /** `1 new project`, `3 new projects`, with the count grouped. */
  static counted(count: number, [singular, plural]: readonly [string, string]): string {
    return `${MockText.grouped(String(count))} ${count === 1 ? singular : plural}`;
  }

  static entries(count: number): string {
    return MockDataCopy.counted(count, MOCK_IMPORT.nouns.entry);
  }

  /** `Import 3 entries`, or `Nothing new to import`. */
  static importLabel(entries: number): string {
    if (entries === 0) return MOCK_IMPORT.nothingNew;
    return `${MOCK_IMPORT.button} ${MockDataCopy.entries(entries)}`;
  }

  /** `Imported 3 entries from Clockify · 1 new project`; a zero count is left out. */
  static importDone(entries: number, projects: number, tags: number): string {
    const extras = [
      [projects, MOCK_IMPORT.nouns.project],
      [tags, MOCK_IMPORT.nouns.tag],
    ] as const;
    const parts = extras
      .filter(([count]) => count > 0)
      .map(([count, nouns]) => MockDataCopy.counted(count, nouns));
    const head = `${MOCK_IMPORT.doneMessage.prefix}${MockDataCopy.entries(entries)}${MOCK_IMPORT.doneMessage.source}`;
    return [head, ...parts].join(MOCK_IMPORT.subtitleSeparator);
  }

  /** `Dec 11, 2026 10:24`. */
  static madeAt(date: Date): string {
    return `${DateText.full(date)} ${MockDataCopy.pad(date.getHours())}:${MockDataCopy.pad(date.getMinutes())}`;
  }

  static backupName(date: Date): string {
    return `${MOCK_RESTORE.backupPrefix}${DateText.iso(date)}${MOCK_RESTORE.backupExtension}`;
  }

  /** `tallyhour-before-restore-2026-12-11_102400.db`. */
  static safetyCopyName(date: Date): string {
    const time = [date.getHours(), date.getMinutes(), date.getSeconds()].map(MockDataCopy.pad);
    return `${MOCK_RESTORE.safetyPrefix}${DateText.iso(date)}_${time.join("")}${MOCK_RESTORE.safetyExtension}`;
  }

  static restoreWarning(currentEntries: number): string {
    const { prefix, suffix } = MOCK_RESTORE.warning;
    return `${prefix}${MockDataCopy.entries(currentEntries)}${suffix}`;
  }

  private static pad(value: number): string {
    return String(value).padStart(2, "0");
  }
}
