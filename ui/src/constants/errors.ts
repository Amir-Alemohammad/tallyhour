export const INTERNAL_ERROR_CODE = "internal";
export const DATABASE_ERROR_CODE = "database";
export const IO_ERROR_CODE = "io";
export const INVALID_INPUT_ERROR_CODE = "invalid_input";
export const DUPLICATE_NAME_ERROR_CODE = "duplicate_name";

/** Codes whose raw text is for logs, never for the user. */
export const HIDDEN_ERROR_CODES: readonly string[] = [
  DATABASE_ERROR_CODE,
  IO_ERROR_CODE,
  INTERNAL_ERROR_CODE,
];

/** Project save failures the dialog shows under its fields instead of a toast. */
export const PROJECT_INLINE_ERROR_CODES: readonly string[] = [
  INVALID_INPUT_ERROR_CODE,
  DUPLICATE_NAME_ERROR_CODE,
];

/** Month override failures shown on the row or add row instead of a toast. */
export const OVERRIDE_INLINE_ERROR_CODES: readonly string[] = [INVALID_INPUT_ERROR_CODE];
