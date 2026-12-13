use tallyhour_core::types::Period;

use crate::constants::{
    FILE_NAME_DATE_FORMAT, FILE_NAME_DATE_SEPARATOR, FILE_NAME_PART_SEPARATOR, FILE_NAME_PREFIX,
};
use crate::types::{ExportFormat, ReportKind};

/// Builds `tallyhour-<report>-<start>_<end>.<ext>`; the only place a file name is made.
pub struct ExportFileName;

impl ExportFileName {
    pub fn of(kind: ReportKind, period: &Period, format: ExportFormat) -> String {
        format!(
            "{FILE_NAME_PREFIX}{sep}{}{sep}{}{FILE_NAME_DATE_SEPARATOR}{}.{}",
            kind.slug(),
            period.start.format(FILE_NAME_DATE_FORMAT),
            period.end.format(FILE_NAME_DATE_FORMAT),
            format.extension(),
            sep = FILE_NAME_PART_SEPARATOR,
        )
    }
}
