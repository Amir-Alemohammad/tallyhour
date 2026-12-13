use std::path::Path;

/// The last part of a path as text, empty when it has none.
pub struct PathName;

impl PathName {
    pub fn of(path: &Path) -> String {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}
