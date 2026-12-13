use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use super::PathName;
use crate::constants::{BYTES_PER_MB, NOT_A_FILE, TOO_LARGE_PREFIX, TOO_LARGE_SUFFIX};
use crate::errors::AppError;
use crate::types::PickedFile;

/// Reads a picked file into memory, never more than the cap.
pub struct PickedFileReader;

impl PickedFileReader {
    /// Refuses anything that is not a regular file, before opening it (opening a FIFO would
    /// wait for a writer) and again on the open handle. The size from the file system is only
    /// a quick check: the read itself stops one byte past the cap, so a file that grows
    /// meanwhile, or reports no size, cannot be read unbounded.
    pub fn read(path: &Path, max_bytes: u64) -> Result<PickedFile, AppError> {
        Self::require_regular(&fs::metadata(path).map_err(Self::io)?)?;
        let file = File::open(path).map_err(Self::io)?;
        let metadata = file.metadata().map_err(Self::io)?;
        Self::require_regular(&metadata)?;
        if metadata.len() > max_bytes {
            return Err(Self::too_large(max_bytes));
        }
        let mut bytes = Vec::new();
        file.take(max_bytes + 1)
            .read_to_end(&mut bytes)
            .map_err(Self::io)?;
        if bytes.len() as u64 > max_bytes {
            return Err(Self::too_large(max_bytes));
        }
        Ok(PickedFile {
            name: PathName::of(path),
            bytes,
        })
    }

    fn require_regular(metadata: &fs::Metadata) -> Result<(), AppError> {
        if metadata.is_file() {
            return Ok(());
        }
        Err(AppError::InvalidInput(NOT_A_FILE.into()))
    }

    fn too_large(max_bytes: u64) -> AppError {
        AppError::InvalidInput(format!(
            "{TOO_LARGE_PREFIX}{}{TOO_LARGE_SUFFIX}",
            max_bytes / BYTES_PER_MB
        ))
    }

    fn io(error: std::io::Error) -> AppError {
        AppError::Io(error.to_string())
    }
}
