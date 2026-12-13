import { EXPORT_TEXT, FORMAT_OPTIONS } from "../constants/export";
import type { ExportFormat } from "../types/generated/ExportFormat";
import type { ExportOptionKey } from "../types/generated/ExportOptionKey";
import type { GroupBy } from "../types/generated/GroupBy";
import { ReportsCopy } from "./ReportsCopy";

/** The export dialog texts that depend on a choice. */
export class ExportCopy {
  static optionLabel(key: ExportOptionKey, groupBy: GroupBy): string {
    switch (key) {
      case "salary":
        return EXPORT_TEXT.salaryOption;
      case "groups":
        return EXPORT_TEXT.groupsOption(ReportsCopy.groupNoun(groupBy));
      case "entries":
        return EXPORT_TEXT.entriesOption;
      case "signature":
        return EXPORT_TEXT.signatureOption;
    }
  }

  static downloadLabel(format: ExportFormat): string {
    const label = FORMAT_OPTIONS.find((option) => option.value === format)?.label ?? format;
    return EXPORT_TEXT.download(label);
  }
}
