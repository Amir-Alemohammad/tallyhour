use crate::constants::{MENU_MNEMONIC, MENU_MNEMONIC_ESCAPED};

/// Menu text taken from the user's data, so an `&` shows as itself instead of underlining the
/// next letter.
pub struct MenuLabel;

impl MenuLabel {
    pub fn literal(text: &str) -> String {
        text.replace(MENU_MNEMONIC, MENU_MNEMONIC_ESCAPED)
    }
}
