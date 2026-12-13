import { invoke } from "@tauri-apps/api/core";
import { INTERNAL_ERROR_CODE } from "../constants/errors";
import type { CommandName } from "../types/api";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";

export class TauriBridge {
  /** Rejects only with an `AppErrorPayload`. */
  static async invoke<T>(command: CommandName, args?: Record<string, unknown>): Promise<T> {
    try {
      return await invoke<T>(command, args);
    } catch (failure) {
      throw TauriBridge.toPayload(failure);
    }
  }

  static toPayload(failure: unknown): AppErrorPayload {
    if (TauriBridge.isPayload(failure)) return failure;
    return { code: INTERNAL_ERROR_CODE, message: TauriBridge.messageOf(failure) };
  }

  private static isPayload(value: unknown): value is AppErrorPayload {
    if (typeof value !== "object" || value === null) return false;
    const candidate = value as Record<string, unknown>;
    return typeof candidate.code === "string" && typeof candidate.message === "string";
  }

  private static messageOf(failure: unknown): string {
    return failure instanceof Error ? failure.message : String(failure);
  }
}
