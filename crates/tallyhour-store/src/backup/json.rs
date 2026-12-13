use crate::constants::{
    BACKUP_APP, BACKUP_DAMAGED, BACKUP_KIND, BACKUP_NEWER, BACKUP_NOT_A_BACKUP, BACKUP_SCHEMA,
};
use crate::database::Database;
use crate::error::StoreError;
use crate::types::backup::{BackupDocument, BackupHeader};

/// Writes a backup as pretty JSON and reads one back, refusing foreign,
/// newer and damaged files with their exact copy.
pub struct BackupJson;

impl BackupJson {
    pub fn to_bytes(doc: &BackupDocument) -> Result<Vec<u8>, StoreError> {
        Ok(serde_json::to_vec_pretty(doc)?)
    }

    /// Checks the header alone first, so a newer file is reported as newer
    /// even when its body no longer fits this version's shape.
    pub fn parse(bytes: &[u8]) -> Result<BackupDocument, StoreError> {
        let header: BackupHeader =
            serde_json::from_slice(bytes).map_err(|_| Self::refuse(BACKUP_NOT_A_BACKUP))?;
        if header.app != BACKUP_APP || header.kind != BACKUP_KIND {
            return Err(Self::refuse(BACKUP_NOT_A_BACKUP));
        }
        if header.schema > BACKUP_SCHEMA || header.db_version > Database::latest_version() {
            return Err(Self::refuse(BACKUP_NEWER));
        }
        serde_json::from_slice(bytes).map_err(|_| Self::refuse(BACKUP_DAMAGED))
    }

    fn refuse(message: &str) -> StoreError {
        StoreError::InvalidBackup(message.to_string())
    }
}
