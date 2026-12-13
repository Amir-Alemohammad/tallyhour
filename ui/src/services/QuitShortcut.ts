import type { KeyChord } from "../types/keys";

/**
 * Ctrl+Q or Cmd+Q, which quits the app. It matches the physical Q key, so it also works on
 * non-Latin layouts. Pressing it while typing quits too, and an uncommitted description is lost.
 */
export class QuitShortcut {
  static matches(event: KeyChord): boolean {
    const modified = event.ctrlKey || event.metaKey;
    return modified && !event.altKey && !event.shiftKey && event.code === "KeyQ";
  }
}
