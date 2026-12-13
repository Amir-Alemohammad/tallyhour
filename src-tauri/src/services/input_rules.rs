use std::ops::RangeInclusive;

use crate::errors::AppError;

/// Pure checks shared by every form the services validate.
pub struct InputRules;

impl InputRules {
    const HEX_COLOR_DIGITS: usize = 6;

    /// The text without surrounding blanks, or `None` when nothing is left.
    pub fn trimmed(text: &str) -> Option<&str> {
        Some(text.trim()).filter(|text| !text.is_empty())
    }

    /// As `trimmed`, failing with `InvalidInput(empty_message)` when nothing is left.
    pub fn required<'t>(text: &'t str, empty_message: &str) -> Result<&'t str, AppError> {
        Self::trimmed(text).ok_or_else(|| AppError::InvalidInput(empty_message.to_string()))
    }

    /// A number written with digits only (after trimming) that lies in `range`.
    pub fn whole_number(text: &str, range: RangeInclusive<u32>) -> Option<u32> {
        let text = text.trim();
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        text.parse().ok().filter(|number| range.contains(number))
    }

    /// `#` followed by six hex digits.
    pub fn hex_color(text: &str) -> bool {
        text.strip_prefix('#').is_some_and(|digits| {
            digits.len() == Self::HEX_COLOR_DIGITS
                && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    }
}
