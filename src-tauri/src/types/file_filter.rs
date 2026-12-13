use tallyhour_export::types::ExportFormat;

/// One dialog filter: its name and the extension (no dot) it lets through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileFilter {
    pub label: &'static str,
    pub extension: &'static str,
}

impl From<ExportFormat> for FileFilter {
    fn from(format: ExportFormat) -> FileFilter {
        FileFilter {
            label: format.label(),
            extension: format.extension(),
        }
    }
}
