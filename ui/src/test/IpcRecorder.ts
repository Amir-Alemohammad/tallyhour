import { mockIPC } from "@tauri-apps/api/mocks";

/** Installs a `mockIPC` handler that records every command call. */
export class IpcRecorder {
  static start(reply: unknown = null): Array<[string, unknown]> {
    const calls: Array<[string, unknown]> = [];
    mockIPC((cmd, args) => {
      calls.push([cmd, args]);
      return reply;
    });
    return calls;
  }
}
