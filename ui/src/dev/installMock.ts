import { mockIPC } from "@tauri-apps/api/mocks";
import { MockBackend } from "./MockBackend";

/** Answers every IPC call from an in-memory `MockBackend` (dev mode `mock` only). */
export function installMock(): void {
  const backend = new MockBackend(() => Date.now());
  mockIPC((cmd, args) => backend.handle(cmd, (args ?? {}) as Record<string, unknown>));
}
