import { HIDDEN_ERROR_CODES } from "../constants/errors";
import { MESSAGES } from "../constants/messages";
import { TauriBridge } from "../services/TauriBridge";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";
import type { ToastStore } from "./ToastStore";

/** Runs an API action and reports a failure: a toast, or back to the caller's form. */
export class ErrorReporter {
  constructor(private readonly toasts: ToastStore) {}

  /** Resolves to the action's result, or `null` after toasting a failure. */
  async run<T>(action: () => Promise<T>): Promise<T | null> {
    try {
      return await action();
    } catch (failure) {
      this.toast(TauriBridge.toPayload(failure));
      return null;
    }
  }

  /** Like `run`, but a failure whose code is in `inlineCodes` goes to `oninline` instead of a toast. */
  async attempt<T>(
    action: () => Promise<T>,
    inlineCodes: readonly string[],
    oninline: (message: string) => void,
  ): Promise<T | null> {
    try {
      return await action();
    } catch (failure) {
      const payload = TauriBridge.toPayload(failure);
      if (inlineCodes.includes(payload.code)) oninline(payload.message);
      else this.toast(payload);
      return null;
    }
  }

  private toast(payload: AppErrorPayload): void {
    if (HIDDEN_ERROR_CODES.includes(payload.code)) {
      console.error(payload);
      this.toasts.show(MESSAGES.somethingWrong);
    } else {
      this.toasts.show(payload.message);
    }
  }
}
