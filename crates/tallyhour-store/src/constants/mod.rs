pub const PRAGMA_JOURNAL_MODE: &str = "journal_mode";
pub const PRAGMA_FOREIGN_KEYS: &str = "foreign_keys";
pub const PRAGMA_BUSY_TIMEOUT: &str = "busy_timeout";

pub const JOURNAL_MODE: &str = "WAL";
pub const FOREIGN_KEYS_ON: &str = "ON";
pub const BUSY_TIMEOUT_MS: i64 = 5000;

/// Embedded migrations as `(version, sql)`, in ascending version order.
pub const MIGRATIONS: [(i64, &str); 1] = [(1, include_str!("../../migrations/0001_init.sql"))];

/// Column list matching `EntryRepo`'s row mapping.
pub const ENTRY_COLUMNS: &str = "id, description, project_id, billable, start_utc, end_utc";

/// Key of the single JSON settings row.
pub const SETTINGS_KEY_APP: &str = "app";

/// Refusal when an import has fewer colors than new projects.
pub const IMPORT_COLOR_MISSING: &str = "a color is needed for each new project";

/// Projects an import creates are billable by default.
pub const IMPORT_DEFAULT_BILLABLE: bool = true;

pub const BACKUP_APP: &str = "tallyhour";
pub const BACKUP_KIND: &str = "backup";
pub const BACKUP_SCHEMA: u32 = 1;

pub const BACKUP_NOT_A_BACKUP: &str = "This file is not a Tallyhour backup";
pub const BACKUP_NEWER: &str =
    "This backup was made by a newer Tallyhour. Update the app to restore it.";
pub const BACKUP_DAMAGED: &str = "This backup is damaged, so nothing was restored";
