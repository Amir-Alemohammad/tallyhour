use chrono::NaiveDate;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::types::Period;

use crate::constants::{ENTRY_PLURAL, ENTRY_SINGULAR};
use crate::types::FigureRow;

/// The figure text the import and restore dialogs share: counts, nouns and date ranges.
pub struct FigureFormat;

impl FigureFormat {
    pub fn row(label: &str, value: String) -> FigureRow {
        FigureRow {
            label: label.to_string(),
            value,
        }
    }

    /// A figure holding a grouped count: `New entries` → `1,204`.
    pub fn count_row(label: &str, count: usize) -> FigureRow {
        Self::row(label, Self::count(count))
    }

    /// `1,204`.
    pub fn count(count: usize) -> String {
        MoneyFormat::group_thousands(&count.to_string())
    }

    /// `1 new project`, `3 new projects`.
    pub fn counted(count: usize, singular: &str, plural: &str) -> String {
        let noun = if count == 1 { singular } else { plural };
        format!("{} {noun}", Self::count(count))
    }

    /// `1 entry`, `1,204 entries`.
    pub fn entries(count: usize) -> String {
        Self::counted(count, ENTRY_SINGULAR, ENTRY_PLURAL)
    }

    /// `Nov 3 – Nov 13, 2026`, from `Period::label`; `None` unless both dates are known.
    pub fn dates(first: Option<NaiveDate>, last: Option<NaiveDate>) -> Option<String> {
        Period::new(first?, last?).ok().map(|period| period.label())
    }
}
