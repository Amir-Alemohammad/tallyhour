import { TauriBridge } from "../services/TauriBridge";
import type { ToastStore } from "./ToastStore";

/** Runs an API action and shows the server's message as a toast when it fails. */
export class ErrorReporter {
  constructor(private readonly toasts: ToastStore) {}

  /** Resolves to the action's result, or `null` after toasting a failure. */
  async run<T>(action: () => Promise<T>): Promise<T | null> {
    try {
      return await action();
    } catch (failure) {
      this.toasts.show(TauriBridge.toPayload(failure).message);
      return null;
    }
  }
}
