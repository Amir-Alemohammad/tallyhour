import type { KeyChord } from "../types/keys";

/**
 * Ctrl+Q or Cmd+Q, which quits the app. A Latin letter is matched by what it types (so AZERTY
 * and Dvorak work); a non-Latin key is matched by the physical Q key. Pressing it while typing
 * quits too, and an uncommitted description is lost.
 */
export class QuitShortcut {
  static matches(event: KeyChord): boolean {
    const modified = event.ctrlKey || event.metaKey;
    return modified && !event.altKey && !event.shiftKey && QuitShortcut.isQ(event);
  }

  private static isQ(event: KeyChord): boolean {
    if (/^[a-z]$/i.test(event.key)) return event.key.toLowerCase() === "q";
    return event.code === "KeyQ";
  }
}
