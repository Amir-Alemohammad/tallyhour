use tallyhour_core::types::report::Group;

use crate::constants::PROJECT_PALETTE;

/// The swatch a report line is drawn with.
pub struct GroupColors;

impl GroupColors {
    /// The group's own color, else the palette color for its position.
    pub fn of(group: &Group, index: usize) -> String {
        group
            .color
            .clone()
            .unwrap_or_else(|| PROJECT_PALETTE[index % PROJECT_PALETTE.len()].to_string())
    }
}
