use crate::constants::HEX_COLOR_DIGITS;

/// The one color format projects store, shared by the forms and the restore.
pub struct HexColor;

impl HexColor {
    /// `#` followed by six hex digits.
    pub fn is_valid(text: &str) -> bool {
        text.strip_prefix('#').is_some_and(|digits| {
            digits.len() == HEX_COLOR_DIGITS && digits.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
    }
}
