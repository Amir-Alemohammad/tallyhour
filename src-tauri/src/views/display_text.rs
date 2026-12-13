use crate::constants::{ENTRY_PLURAL, ENTRY_SINGULAR};

/// App-only report copy; number text lives in core's `NumberText`.
pub struct DisplayText;

impl DisplayText {
    /// `1 entry`, `71 entries`.
    pub fn entries(count: usize) -> String {
        let noun = if count == 1 {
            ENTRY_SINGULAR
        } else {
            ENTRY_PLURAL
        };
        format!("{count} {noun}")
    }
}
