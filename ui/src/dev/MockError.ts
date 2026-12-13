import { MOCK_ERROR_CODES, MOCK_PROJECT_HAS_ENTRIES } from "../constants/mock";
import type { AppErrorPayload } from "../types/generated/AppErrorPayload";

/** The `AppErrorPayload`s the Rust commands reject with, built for the mock. */
export class MockError {
  static notFound(): AppErrorPayload {
    return { code: MOCK_ERROR_CODES.notFound, message: "not found" };
  }

  static invalid(message: string): AppErrorPayload {
    return { code: MOCK_ERROR_CODES.invalidInput, message };
  }

  static duplicate(name: string): AppErrorPayload {
    return { code: MOCK_ERROR_CODES.duplicateName, message: `The name “${name}” is already taken` };
  }

  static projectHasEntries(): AppErrorPayload {
    return {
      code: MOCK_ERROR_CODES.projectHasEntries,
      message: MOCK_PROJECT_HAS_ENTRIES,
    };
  }
}
