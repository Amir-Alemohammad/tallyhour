use crate::services::Staging;
use crate::types::{StagedBackup, StagedImport};

/// Files picked in a native dialog and waiting for the user's confirmation; managed state.
#[derive(Default)]
pub struct PendingFiles {
    pub import: Staging<StagedImport>,
    pub restore: Staging<StagedBackup>,
}
