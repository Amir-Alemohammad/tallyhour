use tallyhour_core::types::clockify::{ClockifyTable, DateDetection};

/// A picked Clockify file, parsed once and waiting for the user's confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedImport {
    pub file_name: String,
    pub table: ClockifyTable,
    pub detection: DateDetection,
}
