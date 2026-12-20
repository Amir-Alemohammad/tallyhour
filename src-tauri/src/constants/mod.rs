//! Fixed names and codes shared across the app crate.

use crate::types::FileFilter;

/// Folder created under the system data dir (`~/.local/share`, `~/Library/Application Support`).
pub const DATA_DIR_NAME: &str = "tallyhour";
pub const DB_FILE_NAME: &str = "tallyhour.db";
/// Dev and test override for the data folder; used only when it is an absolute path.
pub const DATA_DIR_ENV: &str = "TALLYHOUR_DATA_DIR";
/// The zone name used when the computer's own cannot be read.
pub const FALLBACK_ZONE_NAME: &str = "UTC";
/// Logged before the error when a restore leaves the settings unreadable and the zone in use is kept.
pub const RESTORE_ZONE_KEPT: &str =
    "restore: cannot read the restored settings, keeping the time zone in use: ";
/// Logged before the error when the saved time zone cannot be read at start-up.
pub const ZONE_LOAD_FAILED: &str = "time zone: cannot read the settings, using the system zone: ";
/// Start of the message when a time zone name is not in the catalog; the name follows.
pub const UNKNOWN_TIME_ZONE: &str = "Unknown time zone: ";
/// Label of the System choice in the time zone list; the zone name goes in the brackets.
pub const SYSTEM_ZONE_LABEL: &str = "System";
pub const MAIN_WINDOW_LABEL: &str = "main";

pub const ERROR_NOT_FOUND: &str = "not_found";
pub const ERROR_DUPLICATE_NAME: &str = "duplicate_name";
pub const ERROR_PROJECT_HAS_ENTRIES: &str = "project_has_entries";
pub const ERROR_INVALID_INPUT: &str = "invalid_input";
pub const ERROR_DATABASE: &str = "database";
pub const ERROR_IO: &str = "io";
pub const ERROR_INTERNAL: &str = "internal";

pub const TODAY_PREFIX: &str = "Today · ";
pub const TIME_RANGE_SEPARATOR: &str = " – ";
pub const MAX_RECENT_DAYS: u32 = 3660;
pub const RUNNING_ENTRY_SPAN: &str = "Stop the timer before changing its times";

/// Colors given to quick-created projects, in turn.
pub const PROJECT_PALETTE: [&str; 8] = [
    "#4C8DFF", "#F28C38", "#A77BF3", "#2BB3A3", "#E5484D", "#E6B422", "#3DD68C", "#8A949B",
];
pub const EMPTY_PROJECT_NAME: &str = "Give the project a name";
pub const EMPTY_TAG_NAME: &str = "Give the tag a name";
pub const INVALID_PROJECT_COLOR: &str = "Pick a color";
pub const INVALID_PROJECT_ESTIMATE: &str = "Enter the estimate as whole hours, 0 for none";
pub const MAX_ESTIMATE_HOURS: u32 = 100_000;
pub const FULL_PERCENT: i64 = 100;
pub const AMOUNT_NOT_A_NUMBER: &str = "Enter a number like 2600 or 18.50";
pub const REMINDER_BAD_TIME: &str = "Use a time like 09:30";
pub const PICK_A_MONTH: &str = "Pick a month";
pub const INVALID_PERIOD: &str = "Pick a valid period";

/// Picker labels, in `PeriodPresets::all()` order.
pub const PRESET_LABELS: [&str; 9] = [
    "Today",
    "Yesterday",
    "This week",
    "Last week",
    "This month",
    "Last month",
    "Last 30 days",
    "This year",
    "Last year",
];

// Reports
pub const ENTRY_SINGULAR: &str = "entry";
pub const ENTRY_PLURAL: &str = "entries";
pub const NOTE_NOT_PAID: &str = "Not paid";
pub const NOTE_DEDUCTED: &str = "Deducted from salary";
pub const NOTE_NOT_DEDUCTED: &str = "Not deducted";
pub const NOTE_SALARY_HOURLY: &str = "Hourly rate × hours";
pub const NOTE_SALARY_OVERTIME_UNPAID: &str = "Monthly salary, overtime not paid";
pub const REQUIRED_NOTE_DEFAULT: &str = "default";
pub const REQUIRED_NOTE_OVERRIDDEN: &str = "set for this month";
pub const REQUIRED_NOTE_SPREAD: &str = "a month, spread over working days";
pub const REQUIRED_NOTE_MONTHS_DIFFER: &str = "Months differ; spread over working days";
pub const CHART_TITLE_DAILY: &str = "Hours per day";
pub const CHART_TITLE_MONTHLY: &str = "Hours per month";
pub const CHART_MAX_TICKS: usize = 5;
/// Tick labels split the buckets into this many gaps.
pub const CHART_TICK_GAPS: usize = 4;
pub const SUBTITLE_SEPARATOR: &str = " · ";
pub const NOTE_PAID_AT_PREFIX: &str = "Paid at ";
pub const NOTE_SALARY_OVERTIME_AT_PREFIX: &str = "Monthly salary, overtime at ";
/// Between a month's required hours and its kind: `145h · default`.
pub const REQUIRED_NOTE_HOURS_SEPARATOR: &str = "h · ";
pub const NO_DESCRIPTION: &str = "(no description)";
pub const TAG_SEPARATOR: &str = ", ";

// Exports
/// Ending of the refusal when an added extension would overwrite an existing file.
pub const SAVE_EXISTS_SUFFIX: &str = " already exists";
/// Open and save dialog filters for the import and backup files.
pub const CLOCKIFY_FILTER: FileFilter = FileFilter {
    label: "Clockify CSV",
    extension: "csv",
};
pub const BACKUP_FILTER: FileFilter = FileFilter {
    label: "Tallyhour backup",
    extension: "json",
};
pub const BYTES_PER_MB: u64 = 1_048_576;
/// Largest Clockify CSV an import reads.
pub const IMPORT_MAX_BYTES: u64 = 50 * BYTES_PER_MB;
/// Largest backup a restore reads.
pub const RESTORE_MAX_BYTES: u64 = 100 * BYTES_PER_MB;
/// Temp names a save tries beside its target before giving up.
pub const SAVE_TEMP_ATTEMPTS: u32 = 8;
/// Refusal when the picked path is not a regular file.
pub const NOT_A_FILE: &str = "Pick a file, not a folder";
pub const TOO_LARGE_PREFIX: &str = "That file is too large (over ";
pub const TOO_LARGE_SUFFIX: &str = " MB)";
/// Refusal when nothing is staged (never picked, cancelled, or already used).
pub const PICK_AGAIN: &str = "Pick the file again";
/// Entry rows the PDF preview shows before it cuts the table.
pub const PREVIEW_ENTRY_ROWS: usize = 14;
pub const PREVIEW_MORE_PREFIX: &str = "… and ";
pub const PREVIEW_MORE_SUFFIX: &str = " more entries";

// Import and backup
/// Skip lines an import preview lists; `… and N more` counts the rest.
pub const IMPORT_SKIPPED_SHOWN: usize = 20;
pub const IMPORT_FIGURE_FORMAT: &str = "Format";
pub const IMPORT_FIGURE_ROWS: &str = "Rows in the file";
pub const IMPORT_FIGURE_DATES: &str = "Dates";
pub const IMPORT_FIGURE_NEW_ENTRIES: &str = "New entries";
pub const IMPORT_FIGURE_EXISTING: &str = "Already in Tallyhour";
pub const IMPORT_FIGURE_SKIPPED: &str = "Skipped";
pub const IMPORT_FIGURE_NEW_PROJECTS: &str = "New projects";
pub const IMPORT_FIGURE_NEW_TAGS: &str = "New tags";
/// A skipped row: `Line 5: the end is not after the start`.
pub const IMPORT_LINE_PREFIX: &str = "Line ";
pub const IMPORT_LINE_SEPARATOR: &str = ": ";
pub const IMPORT_SKIP_BAD_DATE: &str = "unreadable date";
pub const IMPORT_SKIP_BAD_TIME: &str = "unreadable time";
pub const IMPORT_SKIP_NO_END: &str = "no end time";
pub const IMPORT_SKIP_END_NOT_AFTER_START: &str = "the end is not after the start";
/// Ruling R7: the start or the end of the row falls in a fall-back hour (R20).
pub const IMPORT_SKIP_REPEATED_HOUR: &str =
    "the time falls in the hour repeated when clocks went back";
pub const IMPORT_SKIP_BAD_BILLABLE: &str = "billable must be Yes or No";
/// The primary button: `Import` alone while the order is unknown, else `Import 2 entries`.
pub const IMPORT_BUTTON: &str = "Import";
pub const IMPORT_NOTHING_NEW: &str = "Nothing new to import";
pub const IMPORT_PICK_ORDER_FIRST: &str = "Pick the date order first";
/// The done toast: `Imported 2 entries from Clockify · 1 new project · 2 new tags`.
pub const IMPORT_DONE_PREFIX: &str = "Imported ";
pub const IMPORT_DONE_SOURCE: &str = " from Clockify";
pub const IMPORT_NEW_PROJECT: &str = "new project";
pub const IMPORT_NEW_PROJECTS: &str = "new projects";
pub const IMPORT_NEW_TAG: &str = "new tag";
pub const IMPORT_NEW_TAGS: &str = "new tags";
/// Backup file names: `tallyhour-backup-2026-12-13.json`.
pub const BACKUP_FILE_PREFIX: &str = "tallyhour-backup-";
pub const BACKUP_FILE_DATE: &str = "%Y-%m-%d";
/// The copy of the old data a restore writes beside the database file first:
/// `tallyhour-before-restore-2026-12-13_101500.db`, then `…-2.db` when that name is taken.
pub const SAFETY_COPY_STEM: &str = "tallyhour-before-restore-%Y-%m-%d_%H%M%S";
pub const SAFETY_COPY_EXTENSION: &str = ".db";
/// Names a restore tries for its safety copy before refusing.
pub const SAFETY_COPY_ATTEMPTS: u32 = 9;
/// Refusal when every safety copy name is taken; nothing is replaced.
pub const RESTORE_COPY_TAKEN: &str =
    "The current data could not be copied first, so nothing was restored";
pub const RESTORE_FIGURE_MADE: &str = "Backup made";
pub const RESTORE_FIGURE_ENTRIES: &str = "Entries";
pub const RESTORE_FIGURE_PROJECTS: &str = "Projects";
pub const RESTORE_FIGURE_TAGS: &str = "Tags";
pub const RESTORE_FIGURE_OVERRIDES: &str = "Months with different hours";
pub const RESTORE_FIGURE_DATES: &str = "Dates";
pub const RESTORE_FIGURE_RUNNING: &str = "Running timer";
pub const RESTORE_YES: &str = "Yes";
pub const RESTORE_NO: &str = "No";
/// The time after the date in `Backup made`: `Dec 13, 2026 10:15`.
pub const RESTORE_MADE_TIME: &str = "%H:%M";
/// `Restoring replaces all data in Tallyhour, including 5 entries now. The current …`.
pub const RESTORE_WARNING_PREFIX: &str = "Restoring replaces all data in Tallyhour, including ";
pub const RESTORE_WARNING_SUFFIX: &str = " now. The current database is copied next to it first.";
/// The done toast: `Backup restored. The old data was saved as tallyhour-before-restore-….db`.
pub const RESTORE_DONE_PREFIX: &str = "Backup restored. The old data was saved as ";

// Calendar
pub const CALENDAR_FIRST_HOUR: i64 = 7;
pub const CALENDAR_END_HOUR: i64 = 20;
pub const CALENDAR_MIN_BLOCK_MINUTES: i64 = 30;
pub const CALENDAR_TIME_SEPARATOR: &str = "–";
pub const CALENDAR_RUNNING_PREFIX: &str = "running · ";
pub const CALENDAR_RUNNING_END: &str = "now";
pub const MAX_WEEK_OFFSET: i32 = 10_000;

// Tray
pub const TRAY_ID: &str = "main";
/// Text of a tray header line until the tracking shape sets it.
pub const TRAY_HEADER_PLACEHOLDER: &str = "";
pub const TRAY_ITEM_START: &str = "tray-start";
pub const TRAY_ITEM_STOP: &str = "tray-stop";
pub const TRAY_ITEM_OPEN: &str = "tray-open";
pub const TRAY_ITEM_QUIT: &str = "tray-quit";
pub const TRAY_ITEM_DESCRIPTION: &str = "tray-description";
pub const TRAY_ITEM_DETAIL: &str = "tray-detail";
pub const TRAY_TEXT_START: &str = "▶  Start timer";
pub const TRAY_TEXT_STOP: &str = "■  Stop timer";
pub const TRAY_TEXT_OPEN: &str = "Open Tallyhour";
pub const TRAY_TEXT_QUIT: &str = "Quit";
pub const TRAY_DOT: &str = "● ";
pub const TRAY_TOOLTIP: &str = "Tallyhour";
/// Width and height of the tray glyph, in pixels.
pub const TRAY_GLYPH_SIZE: u32 = 32;
/// Glyph color on the dark GNOME top bar.
pub const TRAY_GLYPH_RGB_LINUX: [u8; 3] = [0xF2, 0xF4, 0xF5];
/// Glyph color on macOS; the menu bar recolors it, as it is a template image.
pub const TRAY_GLYPH_RGB_MACOS: [u8; 3] = [0, 0, 0];
/// The app icon's clock ring on its 1024 viewBox: the centre `[x, y]`.
pub const TRAY_GLYPH_RING_CENTER: [f64; 2] = [512.0, 512.0];
/// Radius of the ring's centre line.
pub const TRAY_GLYPH_RING_RADIUS: f64 = 290.0;
/// Half the ring's stroke width.
pub const TRAY_GLYPH_STROKE_RADIUS: f64 = 32.0;
/// The clock hands as segments `[x1, y1, x2, y2]` on the viewBox: the long one, then the
/// short one; the caps are round.
pub const TRAY_GLYPH_HANDS: [[f64; 4]; 2] =
    [[512.0, 330.0, 512.0, 512.0], [512.0, 512.0, 396.0, 590.0]];
/// The clock's left and top outer edge on the viewBox, the ring's stroke included.
pub const TRAY_GLYPH_EDGE: f64 =
    TRAY_GLYPH_RING_CENTER[0] - TRAY_GLYPH_RING_RADIUS - TRAY_GLYPH_STROKE_RADIUS;
/// The width of the clock's outer square on the viewBox.
pub const TRAY_GLYPH_EXTENT: f64 = 2.0 * (TRAY_GLYPH_RING_RADIUS + TRAY_GLYPH_STROKE_RADIUS);
/// Free pixels left around the clock on each side.
pub const TRAY_GLYPH_MARGIN: f64 = 1.0;
/// Each pixel is sampled `TRAY_GLYPH_SUPERSAMPLE` × `TRAY_GLYPH_SUPERSAMPLE` times.
pub const TRAY_GLYPH_SUPERSAMPLE: usize = 4;
pub const TRAY_GLYPH_OPAQUE: u8 = 255;
pub const RGBA_BYTES: usize = 4;
/// Starts a mnemonic in a menu label; doubled, it shows itself.
pub const MENU_MNEMONIC: &str = "&";
pub const MENU_MNEMONIC_ESCAPED: &str = "&&";
/// Logged before the error when the tray cannot be created; the app then runs without it.
pub const TRAY_CREATE_FAILED: &str = "tray: cannot create the tray icon: ";
/// Logged before the error when the tray cannot show a change.
pub const TRAY_UPDATE_FAILED: &str = "tray: cannot update: ";
/// Logged before the error when a tray menu action fails.
pub const TRAY_ACTION_FAILED: &str = "tray: action failed: ";

// Window and app control
pub const EXIT_CODE_OK: i32 = 0;
pub const EVENT_TIMER_CHANGED: &str = "timer-changed";
pub const EVENT_IDLE_PROMPT: &str = "idle-prompt";
/// Logged before the error when an event cannot reach the window.
pub const EVENT_EMIT_FAILED: &str = "event: cannot reach the window: ";

// Idle
/// The refusal of an idle answer that no longer matches the running timer.
pub const IDLE_PROMPT_STALE: &str = "The timer changed since you were away, so nothing was removed";
/// After the minutes of an away label: `12 min`.
pub const AWAY_MINUTES_UNIT: &str = " min";
/// After the hours of an away label: `2 h`.
pub const AWAY_HOURS_UNIT: &str = " h";

// Reminders
/// How long after the reminder time a late wake or launch still reminds.
pub const REMINDER_WINDOW_MINUTES: i64 = 120;
pub const NOTICE_START_TITLE: &str = "Time to start tracking";
pub const NOTICE_START_BODY_PREFIX: &str = "It's past ";
pub const NOTICE_START_BODY_SUFFIX: &str = " and no timer is running.";
pub const NOTICE_LONG_TITLE: &str = "Timer still running";
pub const NOTICE_LONG_BODY_PREFIX: &str = "The timer on ";
pub const NOTICE_LONG_BODY_MIDDLE: &str = " has run for ";
pub const NOTICE_LONG_BODY_SUFFIX: &str = ". Stop it if you forgot.";

// Tracking loop
/// How often the tracking loop ticks.
pub const TICK_MS: u64 = 1000;
pub const TRACKING_THREAD: &str = "tallyhour-tracking";
pub const TRACKING_THREAD_FAILED: &str = "could not start the tracking thread";
/// Logged when a tick panicked; the loop goes on with the next tick.
pub const TRACKING_TICK_PANICKED: &str = "tracking: a tick failed and was skipped";
/// Logged before the error when a tick cannot read the snapshot.
pub const TRACKING_SNAPSHOT_FAILED: &str = "tracking: snapshot failed: ";
/// Consecutive unanswered idle reads (failed or no source) that reuse the last good reading; after that, no source.
pub const IDLE_UNANSWERED_READS_REUSED: u32 = 5;

// Platform adapters
pub const MUTTER_IDLE_BUS: &str = "org.gnome.Mutter.IdleMonitor";
pub const MUTTER_IDLE_PATH: &str = "/org/gnome/Mutter/IdleMonitor/Core";
pub const MUTTER_IDLE_INTERFACE: &str = "org.gnome.Mutter.IdleMonitor";
/// How long a call to the session bus may take before it counts as a failed read.
pub const MUTTER_CALL_TIMEOUT_MS: u64 = 2000;
/// Name of the short-lived thread that opens the session bus connection.
pub const MUTTER_CONNECT_THREAD: &str = "tallyhour-idle-connect";
pub const MUTTER_IDLE_METHOD: &str = "GetIdletime";
/// D-Bus errors that mean this desktop has no idle monitor (as opposed to a passing failure).
pub const MUTTER_MISSING_ERRORS: [&str; 4] = [
    "org.freedesktop.DBus.Error.ServiceUnknown",
    "org.freedesktop.DBus.Error.NameHasNoOwner",
    "org.freedesktop.DBus.Error.UnknownObject",
    "org.freedesktop.DBus.Error.UnknownMethod",
];
/// macOS `kCGAnyInputEventType`: any keyboard, mouse or trackpad event.
pub const MAC_ANY_INPUT_EVENT: u32 = u32::MAX;
/// Logged once, before the error, when the idle time cannot be read from Mutter.
pub const MUTTER_IDLE_FAILED: &str = "idle: cannot read the idle time from Mutter: ";
pub const NOTIFICATION_FAILED: &str = "notification failed: ";

/// What the window remembers between runs: size, position, maximized and so on, but not
/// whether it was hidden to the tray, so the next start always shows the window.
pub const WINDOW_STATE_FLAGS: tauri_plugin_window_state::StateFlags =
    tauri_plugin_window_state::StateFlags::all()
        .difference(tauri_plugin_window_state::StateFlags::VISIBLE);
pub const WINDOW_STATE_SAVE_FAILED: &str = "Tallyhour could not save the window size: ";
