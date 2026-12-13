use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::constants::EXPORT_EXISTS_SUFFIX;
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
    /// so a failure never destroys an existing file.
    pub fn write(target: &Path, bytes: &[u8]) -> Result<ExportSaved, AppError> {
        let temp = Self::temp_path(target);
        Self::write_and_rename(&temp, target, bytes).map_err(|error| {
            let _ = fs::remove_file(&temp);
            AppError::Io(error.to_string())
        })?;
        Ok(ExportSaved {
            file_name: Self::name_of(target),
            path: target.to_string_lossy().into_owned(),
        })
    }

    fn write_and_rename(temp: &Path, target: &Path, bytes: &[u8]) -> std::io::Result<()> {
        let mut file = File::create_new(temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(temp, target)
    }

    fn temp_path(target: &Path) -> PathBuf {
        let mut name = target.as_os_str().to_owned();
        name.push(format!(".{}.tmp", std::process::id()));
        PathBuf::from(name)
    }

    fn refuse_unconfirmed_overwrite(picked: &Path, target: &Path) -> Result<(), AppError> {
        if picked == target || !target.exists() {
            return Ok(());
        }
        Err(AppError::InvalidInput(format!(
            "{}{EXPORT_EXISTS_SUFFIX}",
            Self::name_of(target)
        )))
    }

    fn name_of(path: &Path) -> String {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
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
