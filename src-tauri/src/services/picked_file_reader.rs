use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::constants::BYTES_PER_MB;
use crate::errors::AppError;
use crate::types::PickedFile;

/// Reads a picked file into memory, never more than the cap.
pub struct PickedFileReader;

impl PickedFileReader {
    /// Refuses anything that is not a regular file. The size from the file system is only a
    /// quick check: the read itself stops one byte past the cap, so a file that grows
    /// meanwhile cannot be read unbounded.
    pub fn read(path: &Path, max_bytes: u64) -> Result<PickedFile, AppError> {
        let file = File::open(path).map_err(Self::io)?;
        let metadata = file.metadata().map_err(Self::io)?;
        if !metadata.is_file() {
            return Err(AppError::InvalidInput("Pick a file, not a folder".into()));
        }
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
            name: Self::name_of(path),
            bytes,
        })
    }

    fn name_of(path: &Path) -> String {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    fn too_large(max_bytes: u64) -> AppError {
        AppError::InvalidInput(format!(
            "That file is too large (over {} MB)",
            max_bytes / BYTES_PER_MB
        ))
    }

    fn io(error: std::io::Error) -> AppError {
        AppError::Io(error.to_string())
    }
}
