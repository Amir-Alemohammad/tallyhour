use crate::types::SectionKind;

pub const EMPTY_TEXT: &str = "—";
pub const YES: &str = "Yes";
pub const NO: &str = "No";
pub const PERCENT_SIGN: &str = "%";
pub const DATE_ISO_FORMAT: &str = "%Y-%m-%d";
pub const TIME_HM_FORMAT: &str = "%H:%M";
pub const END_DAY_MARKER_PREFIX: &str = " (+";
pub const END_DAY_MARKER_SUFFIX: &str = "d)";
pub const COLUMN_ITEM: &str = "Item";
pub const COLUMN_VALUE: &str = "Value";
pub const ITEM_PRINT_WIDTH: u8 = 70;
pub const VALUE_PRINT_WIDTH: u8 = 30;
pub const SHEET_SUMMARY: &str = "Summary";
pub const SETTINGS_PRINT_TITLE: &str = "Pay settings used";
pub const HOURS_PRINT_TITLE: &str = "Hours";
pub const PAY_PRINT_TITLE: &str = "Pay";
pub const WEEKLY_CHART_PRINT_TITLE: &str = "Hours by week";
pub const SUMMARY_KINDS: [SectionKind; 3] =
    [SectionKind::Hours, SectionKind::Pay, SectionKind::Settings];
