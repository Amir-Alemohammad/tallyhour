use crate::constants::{
    MAX_AMOUNT, MAX_AMOUNT_DECIMAL_PLACES, MAX_REQUIRED_HOURS, MIN_OVERRIDE_HOURS,
    MIN_REQUIRED_HOURS, MIN_TRACKING_VALUE,
};

/// User-facing settings validation messages, built from the limits they describe.
pub struct SettingsMessages;

impl SettingsMessages {
    pub fn amount_negative() -> String {
        "Enter an amount of 0 or more".to_string()
    }

    pub fn amount_decimals() -> String {
        format!("Use at most {MAX_AMOUNT_DECIMAL_PLACES} decimal places")
    }

    pub fn amount_too_large() -> String {
        format!("Enter at most {MAX_AMOUNT}")
    }

    pub fn required_hours_range() -> String {
        format!("Enter whole hours from {MIN_REQUIRED_HOURS} to {MAX_REQUIRED_HOURS}")
    }

    pub fn override_hours_range() -> String {
        format!("Enter whole hours from {MIN_OVERRIDE_HOURS} to {MAX_REQUIRED_HOURS}")
    }

    pub fn idle_minutes_min() -> String {
        format!("Enter at least {MIN_TRACKING_VALUE} minute")
    }

    pub fn long_timer_hours_min() -> String {
        format!("Enter at least {MIN_TRACKING_VALUE} hour")
    }
}
