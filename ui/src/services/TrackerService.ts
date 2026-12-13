import { COMMANDS } from "../constants/commands";
import type { TrackerApi } from "../types/api";
import type { EntryFields } from "../types/generated/EntryFields";
import type { EntryView } from "../types/generated/EntryView";
import type { RecentEntries } from "../types/generated/RecentEntries";
import type { SpanInput } from "../types/generated/SpanInput";
import type { WeekTotal } from "../types/generated/WeekTotal";
import { TauriBridge } from "./TauriBridge";

export class TrackerService implements TrackerApi {
  getRunning(): Promise<EntryView | null> {
    return TauriBridge.invoke(COMMANDS.getRunning);
  }
  startTimer(fields: EntryFields): Promise<EntryView> {
    return TauriBridge.invoke(COMMANDS.startTimer, { fields });
  }
  stopTimer(): Promise<EntryView | null> {
    return TauriBridge.invoke(COMMANDS.stopTimer);
  }
  discardTimer(): Promise<boolean> {
    return TauriBridge.invoke(COMMANDS.discardTimer);
  }
  updateRunning(fields: EntryFields): Promise<EntryView | null> {
    return TauriBridge.invoke(COMMANDS.updateRunning, { fields });
  }
  continueEntry(id: number): Promise<EntryView> {
    return TauriBridge.invoke(COMMANDS.continueEntry, { id });
  }
  createEntry(fields: EntryFields, span: SpanInput): Promise<EntryView> {
    return TauriBridge.invoke(COMMANDS.createEntry, { fields, span });
  }
  updateEntry(id: number, fields: EntryFields, span: SpanInput | null): Promise<EntryView> {
    return TauriBridge.invoke(COMMANDS.updateEntry, { id, fields, span });
  }
  deleteEntry(id: number): Promise<EntryView> {
    return TauriBridge.invoke(COMMANDS.deleteEntry, { id });
  }
  restoreEntry(fields: EntryFields, startUtcMs: number, endUtcMs: number): Promise<EntryView> {
    return TauriBridge.invoke(COMMANDS.restoreEntry, {
      fields,
      start_utc_ms: startUtcMs,
      end_utc_ms: endUtcMs,
    });
  }
  listRecent(days: number): Promise<RecentEntries> {
    return TauriBridge.invoke(COMMANDS.listRecent, { days });
  }
  weekTotal(): Promise<WeekTotal> {
    return TauriBridge.invoke(COMMANDS.weekTotal);
  }
}
