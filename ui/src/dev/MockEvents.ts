import { emit } from "@tauri-apps/api/event";
import { COMMANDS } from "../constants/commands";
import { EVENTS } from "../constants/events";

/** The events Rust emits after a command, replayed by the dev mock. */
export class MockEvents {
  /** Rust announces a restore with `timer-changed`, so the tracker and views reload. */
  static afterCommand(cmd: string): void {
    if (cmd === COMMANDS.restoreConfirm) void emit(EVENTS.timerChanged, null);
  }
}
