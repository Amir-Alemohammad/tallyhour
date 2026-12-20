use serde::{Deserialize, Serialize};

use super::Cell;

/// How a cell's value reads: extra hours amber, missing hours red, all else plain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum CellTone {
    Plain,
    Extra,
    Missing,
}

impl CellTone {
    pub fn of(cell: &Cell) -> CellTone {
        match cell {
            Cell::SignedMinutes(minutes) if *minutes > 0 => CellTone::Extra,
            Cell::SignedMinutes(minutes) if *minutes < 0 => CellTone::Missing,
            _ => CellTone::Plain,
        }
    }
}
