type KeyChord = Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">;

/** Ctrl+Q or Cmd+Q, which quits the app. */
export class QuitShortcut {
  static matches(event: KeyChord): boolean {
    const modified = event.ctrlKey || event.metaKey;
    return modified && !event.altKey && !event.shiftKey && event.key.toLowerCase() === "q";
  }
}
