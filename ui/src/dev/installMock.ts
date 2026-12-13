import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { EVENTS } from "../constants/events";
import { MockBackend } from "./MockBackend";

/** Answers every IPC call from an in-memory `MockBackend` (dev mode `mock` only). */
export function installMock(): void {
  const backend = new MockBackend(() => Date.now());
  mockIPC((cmd, args) => backend.handle(cmd, (args ?? {}) as Record<string, unknown>), {
    shouldMockEvents: true,
  });
  window.tallyhourMock = {
    idle: () => {
      const sample = backend.idleSample();
      if (sample !== null) void emit(EVENTS.idlePrompt, sample);
    },
    tray: () => void emit(EVENTS.timerChanged, null),
  };
}
