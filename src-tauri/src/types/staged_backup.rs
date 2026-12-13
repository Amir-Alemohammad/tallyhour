use tallyhour_store::types::backup::BackupDocument;

/// A picked backup, parsed once and waiting for the user's confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StagedBackup {
    pub file_name: String,
    pub doc: BackupDocument,
}
