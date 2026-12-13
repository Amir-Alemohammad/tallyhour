use tallyhour_core::clockify::DateOrderDetector;
use tallyhour_core::types::clockify::ClockifyTable;

use crate::errors::AppError;
use crate::types::{PickedFile, StagedImport};

/// Parses a picked Clockify file once, with no database involved, so that preview and commit
/// never parse it again (and never while holding the database lock).
pub struct ImportReader;

impl ImportReader {
    /// The file's rows and what its dates say about their order. The bytes are dropped here.
    pub fn read(file: PickedFile) -> Result<StagedImport, AppError> {
        let table = ClockifyTable::read(&file.bytes)?;
        let detection = DateOrderDetector::detect(&table)?;
        Ok(StagedImport {
            file_name: file.name,
            table,
            detection,
        })
    }
}
