mod zone;
pub use zone::*;

pub const NO_PROJECT_LABEL: &str = "No project";
pub const NO_PROJECT_COLOR: &str = "#8A949B";
/// Hex digits after the `#` of a project color.
pub const HEX_COLOR_DIGITS: usize = 6;
pub const NO_TAG_LABEL: &str = "(no tag)";
pub const NO_DESCRIPTION_LABEL: &str = "(no description)";
pub const DEFAULT_REQUIRED_HOURS: u32 = 145;
pub const CHART_DAILY_MAX_DAYS: i64 = 62;
pub const MINUTES_PER_HOUR: i64 = 60;
pub const MINUTES_PER_DAY: i64 = 24 * MINUTES_PER_HOUR;
pub const THOUSANDS_GROUP: usize = 3;
pub const DEFAULT_IDLE_MINUTES: u32 = 10;
pub const DEFAULT_REMINDER_HOUR: u32 = 9;
pub const DEFAULT_REMINDER_MINUTE: u32 = 30;
pub const DEFAULT_LONG_TIMER_HOURS: u32 = 10;
pub const MIN_REQUIRED_HOURS: u32 = 1;
pub const MAX_REQUIRED_HOURS: u32 = 744;
/// A month override may be 0: a month with nothing required.
pub const MIN_OVERRIDE_HOURS: u32 = 0;
pub const MIN_TRACKING_VALUE: u32 = 1;
/// 1_000_000_000_000: the largest salary or hourly amount settings accept.
pub const MAX_AMOUNT: rust_decimal::Decimal =
    rust_decimal::Decimal::from_parts(0xD4A5_1000, 0xE8, 0, false, 0);
pub const MONTH_ABBREVIATIONS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const LAST_DAYS_PRESET_LENGTH: i64 = 30;
pub const PERIOD_LABEL_SEPARATOR: &str = " – ";
pub const MAX_AMOUNT_DECIMAL_PLACES: u32 = 4;
/// The largest scale `Ratio::round_to_decimal` accepts (`Decimal`'s maximum).
pub const RATIO_MAX_ROUNDING_SCALE: u32 = 28;
pub const DECIMAL_BASE: i128 = 10;
/// Hours are a `u32` and weekday counts at most 31, so required-minute ratios stay far inside i128.
pub const REQUIRED_MINUTES_BOUNDED: &str = "required-minutes arithmetic is bounded";
/// +-23:59, the widest offset `FixedOffsetZone` accepts.
pub const MAX_ZONE_OFFSET_MINUTES: i32 = 24 * 60 - 1;
pub const DAYS_PER_WEEK: i64 = 7;
pub const MILLIS_PER_SECOND: i64 = 1000;
pub const SECONDS_PER_MINUTE: i64 = 60;
pub const MILLIS_PER_MINUTE: i64 = MILLIS_PER_SECOND * SECONDS_PER_MINUTE;
pub const MILLIS_PER_HOUR: i64 = MILLIS_PER_MINUTE * MINUTES_PER_HOUR;
pub const MILLIS_PER_MINUTE_HALF: i64 = MILLIS_PER_MINUTE / 2;
pub const WEEKDAY_ABBREVIATIONS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
pub const NO_PROJECT_KEY: &str = "-";
pub const LABEL_RANGE_SEPARATOR: &str = "–";
// 1.3
pub const CHART_HEADROOM_FACTOR: rust_decimal::Decimal =
    rust_decimal::Decimal::from_parts(13, 0, 0, false, 1);
pub const CHART_MIN_MAX_MINUTES: i64 = 60;
pub const YEAR_MONTH_SEPARATOR: char = '-';
pub const YEAR_DIGITS: usize = 4;
pub const MONTH_DIGITS: usize = 2;
pub const UTC_QUERY_MARGIN_DAYS: u64 = 1;
pub const DATE_FORMAT: &str = "%Y-%m-%d";
pub const TIME_FORMAT: &str = "%H:%M";
pub const DATE_TEXT_LEN: usize = 10;
pub const TIME_TEXT_LEN: usize = 5;
pub const SPAN_EQUAL_TIMES: &str = "end time equals start time";
pub const SPAN_SKIPPED_TIME: &str = "that time does not exist on this date";
pub const SPAN_BAD_DATE: &str = "date must look like 2026-11-03";
pub const SPAN_BAD_TIME: &str = "time must look like 09:30";
pub const PAY_LABEL_MONTHLY_DEDUCT: &str = "Salary for hours worked (up to required)";
pub const PAY_LABEL_MONTHLY_FIXED: &str = "Salary for the period";
pub const PAY_LABEL_HOURLY: &str = "Regular pay";
pub const OVERTIME_LABEL_X1: &str = "1×";
pub const OVERTIME_LABEL_X1_25: &str = "1.25×";
pub const OVERTIME_LABEL_X1_5: &str = "1.5×";
pub const OVERTIME_LABEL_X2: &str = "2×";
pub const OVERTIME_LABEL_UNPAID: &str = "unpaid";
pub const WHOLE_PERCENT: u32 = 100;
pub const SIGN_EXTRA: &str = "+";
pub const SIGN_MISSING: &str = "−";
pub const LABEL_EXTRA_HOURS: &str = "Extra hours";
pub const LABEL_MISSING_HOURS: &str = "Missing hours";
pub const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];
pub const CLOCKIFY_HEADER_PROJECT: &str = "Project";
pub const CLOCKIFY_HEADER_DESCRIPTION: &str = "Description";
pub const CLOCKIFY_HEADER_TAGS: &str = "Tags";
pub const CLOCKIFY_HEADER_BILLABLE: &str = "Billable";
pub const CLOCKIFY_HEADER_START_DATE: &str = "Start Date";
pub const CLOCKIFY_HEADER_START_TIME: &str = "Start Time";
pub const CLOCKIFY_HEADER_END_DATE: &str = "End Date";
pub const CLOCKIFY_HEADER_END_TIME: &str = "End Time";
pub const DATE_ORDER_LABEL_DAY_FIRST: &str = "DD/MM/YYYY";
pub const DATE_ORDER_LABEL_MONTH_FIRST: &str = "MM/DD/YYYY";
pub const DATE_ORDER_LABEL_YEAR_FIRST: &str = "YYYY-MM-DD";
pub const CLOCK_STYLE_LABEL_H24: &str = "24-hour";
pub const CLOCK_STYLE_LABEL_H12: &str = "12-hour";
pub const CLOCKIFY_DATE_SEPARATORS: [char; 3] = ['/', '-', '.'];
pub const CLOCKIFY_YEAR_DIGITS: usize = 4;
pub const CLOCKIFY_TAG_SEPARATOR: char = ',';
pub const CLOCKIFY_BILLABLE_YES: [&str; 2] = ["yes", "true"];
pub const CLOCKIFY_BILLABLE_NO: [&str; 2] = ["no", "false"];
pub const HOURS_PER_HALF_DAY: u32 = 12;
