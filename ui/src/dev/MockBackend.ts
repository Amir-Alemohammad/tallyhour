import { COMMANDS } from "../constants/commands";
import type { EntryFields } from "../types/generated/EntryFields";
import type { SpanInput } from "../types/generated/SpanInput";
import type { ThemeChoice } from "../types/generated/ThemeChoice";
import { MockCatalog } from "./MockCatalog";
import { MockDb } from "./MockDb";
import { MockEntries } from "./MockEntries";
import { MockTimer } from "./MockTimer";
import { MockViews } from "./MockViews";

type Args = Record<string, unknown>;
type Handler = (args: Args) => unknown;

/**
 * Dev-only, in-memory stand-in for the Tauri commands, for checking the UI in a browser
 * (`pnpm vite:mock`). It is a sanctioned duplicate of the Rust services (ruling F12):
 * Rust stays the authority, and this is never bundled in a production build.
 */
export class MockBackend {
  private readonly handlers: Record<string, Handler>;

  constructor(now: () => number) {
    const db = new MockDb(now());
    const views = new MockViews(
      () => db.projects,
      () => db.tags,
    );
    const timer = new MockTimer(db, views, now);
    const entries = new MockEntries(db, views, now);
    const catalog = new MockCatalog(db);
    this.handlers = {
      [COMMANDS.getRunning]: () => timer.running(),
      [COMMANDS.startTimer]: (a) => timer.start(a.fields as EntryFields),
      [COMMANDS.stopTimer]: () => timer.stop(),
      [COMMANDS.discardTimer]: () => timer.discard(),
      [COMMANDS.updateRunning]: (a) => timer.updateRunning(a.fields as EntryFields),
      [COMMANDS.continueEntry]: (a) => timer.continueEntry(a.id as number),
      [COMMANDS.createEntry]: (a) => entries.create(a.fields as EntryFields, a.span as SpanInput),
      [COMMANDS.updateEntry]: (a) =>
        entries.update(
          a.id as number,
          a.fields as EntryFields,
          (a.span ?? null) as SpanInput | null,
        ),
      [COMMANDS.deleteEntry]: (a) => entries.delete(a.id as number),
      [COMMANDS.restoreEntry]: (a) =>
        entries.restore(a.fields as EntryFields, a.start_utc_ms as number, a.end_utc_ms as number),
      [COMMANDS.listRecent]: (a) => entries.recent(a.days as number),
      [COMMANDS.weekTotal]: () => entries.weekTotal(),
      [COMMANDS.listProjects]: (a) => catalog.projects(Boolean(a.include_archived)),
      [COMMANDS.listTags]: () => catalog.tags(),
      [COMMANDS.createProject]: (a) => catalog.createProject(a.name as string),
      [COMMANDS.createTag]: (a) => catalog.createTag(a.name as string),
      [COMMANDS.getTheme]: () => catalog.theme(),
      [COMMANDS.setTheme]: (a) => catalog.setTheme(a.theme as ThemeChoice),
    };
  }

  handle(cmd: string, args: Args): unknown {
    const handler = this.handlers[cmd];
    if (!handler) throw new Error(`MockBackend: unknown command ${cmd}`);
    return handler(args ?? {});
  }
}
