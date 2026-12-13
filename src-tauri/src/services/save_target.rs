use std::fs::{self, File};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use super::PathName;
use crate::constants::{SAVE_EXISTS_SUFFIX, SAVE_TEMP_ATTEMPTS};
use crate::errors::AppError;
use crate::types::ExportSaved;

/// The path rules for a file the user chose to save, shared by exports and backups.
pub struct SaveTarget;

impl SaveTarget {
    /// The picked path with `extension` added when missing. The save dialog confirmed the
    /// picked path only, so an extended path that already exists is refused, never replaced.
    pub fn resolve(picked: PathBuf, extension: &str) -> Result<PathBuf, AppError> {
        let target = Self::with_extension(picked.clone(), extension);
        Self::refuse_unconfirmed_overwrite(&picked, &target)?;
        Ok(target)
    }

    /// Writes `bytes` to a temp file in the target's folder, then renames it over the target,
    /// so a failure never destroys an existing file. Replacing by rename gives the target the
    /// new file's permissions, replaces a symlink instead of writing through it, and a crash
    /// can leave a visible `<name>.<pid>.<n>.tmp` beside it. Only a temp file this call
    /// created is ever removed.
    pub fn write(target: &Path, bytes: &[u8]) -> Result<ExportSaved, AppError> {
        let io = |error: std::io::Error| AppError::Io(error.to_string());
        let (temp, file) = Self::create_temp(target).map_err(io)?;
        Self::fill_and_rename(file, &temp, target, bytes).map_err(|error| {
            let _ = fs::remove_file(&temp);
            io(error)
        })?;
        Ok(ExportSaved {
            file_name: PathName::of(target),
            path: target.to_string_lossy().into_owned(),
        })
    }

    /// Claims a temp name that does not exist yet; a taken name is skipped, never reused.
    fn create_temp(target: &Path) -> std::io::Result<(PathBuf, File)> {
        let mut last = ErrorKind::AlreadyExists.into();
        for attempt in 0..SAVE_TEMP_ATTEMPTS {
            let temp = Self::temp_path(target, attempt);
            match File::create_new(&temp) {
                Ok(file) => return Ok((temp, file)),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => last = error,
                Err(error) => return Err(error),
            }
        }
        Err(last)
    }

    fn fill_and_rename(
        mut file: File,
        temp: &Path,
        target: &Path,
        bytes: &[u8],
    ) -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(temp, target)
    }

    fn temp_path(target: &Path, attempt: u32) -> PathBuf {
        let mut name = target.as_os_str().to_owned();
        name.push(format!(".{}.{attempt}.tmp", std::process::id()));
        PathBuf::from(name)
    }

    fn refuse_unconfirmed_overwrite(picked: &Path, target: &Path) -> Result<(), AppError> {
        if picked == target || !target.exists() {
            return Ok(());
        }
        Err(AppError::InvalidInput(format!(
            "{}{SAVE_EXISTS_SUFFIX}",
            PathName::of(target)
        )))
    }

    /// Adds the extension unless the path already ends with it; a trailing dot is dropped.
    fn with_extension(path: PathBuf, wanted: &str) -> PathBuf {
        let has_it = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(wanted));
        if has_it {
            return path;
        }
        let bare = if path.extension().is_some_and(|ext| ext.is_empty()) {
            path.with_extension("")
        } else {
            path
        };
        let mut name = bare.into_os_string();
        name.push(".");
        name.push(wanted);
        PathBuf::from(name)
    }
}
