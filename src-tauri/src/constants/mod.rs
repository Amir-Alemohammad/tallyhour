//! Fixed names and codes shared across the app crate.

/// Folder created under the system data dir (`~/.local/share`, `~/Library/Application Support`).
pub const DATA_DIR_NAME: &str = "tallyhour";
pub const DB_FILE_NAME: &str = "tallyhour.db";
/// Dev and test override for the data folder; used only when it is an absolute path.
pub const DATA_DIR_ENV: &str = "TALLYHOUR_DATA_DIR";
pub const MAIN_WINDOW_LABEL: &str = "main";

pub const ERROR_NOT_FOUND: &str = "not_found";
pub const ERROR_DUPLICATE_NAME: &str = "duplicate_name";
pub const ERROR_PROJECT_HAS_ENTRIES: &str = "project_has_entries";
pub const ERROR_INVALID_INPUT: &str = "invalid_input";
pub const ERROR_DATABASE: &str = "database";
pub const ERROR_IO: &str = "io";
pub const ERROR_INTERNAL: &str = "internal";

pub const POISONED_DB_LOCK: &str = "the database lock was poisoned by an earlier failure";

pub const TODAY_PREFIX: &str = "Today · ";
pub const TIME_RANGE_SEPARATOR: &str = " – ";
pub const MAX_RECENT_DAYS: u32 = 3660;
pub const RUNNING_ENTRY_SPAN: &str = "Stop the timer before changing its times";
