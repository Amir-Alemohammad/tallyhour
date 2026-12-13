use tallyhour_core::types::Rounding;

use crate::constants::{FOOTER_EXACT, FOOTER_ROUNDED, ROUNDING_MINUTES_SUFFIX, ROUNDING_OFF};

/// The words for a rounding setting, read from the step core exposes.
pub struct RoundingText;

impl RoundingText {
    /// `Off`, `5 min`, `15 min` or `30 min`.
    pub fn label(rounding: Rounding) -> String {
        match rounding.minutes() {
            None => ROUNDING_OFF.to_string(),
            Some(step) => format!("{step} {ROUNDING_MINUTES_SUFFIX}"),
        }
    }

    /// `exact times` or `rounded to 15 min`.
    pub fn footer(rounding: Rounding) -> String {
        match rounding.minutes() {
            None => FOOTER_EXACT.to_string(),
            Some(step) => format!("{FOOTER_ROUNDED} {step} {ROUNDING_MINUTES_SUFFIX}"),
        }
    }
}
