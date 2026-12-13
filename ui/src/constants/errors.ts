export const INTERNAL_ERROR_CODE = "internal";
export const DATABASE_ERROR_CODE = "database";
export const IO_ERROR_CODE = "io";

/** Codes whose raw text is for logs, never for the user. */
export const HIDDEN_ERROR_CODES: readonly string[] = [
  DATABASE_ERROR_CODE,
  IO_ERROR_CODE,
  INTERNAL_ERROR_CODE,
];
