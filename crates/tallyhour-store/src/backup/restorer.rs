use super::check::BackupCheck;
use super::writer::BackupWriter;
use crate::database::Database;
use crate::error::StoreError;
use crate::types::backup::BackupDocument;

/// Replaces all data with a backup's, or changes nothing.
pub struct Restorer<'a> {
    db: &'a Database,
}

impl<'a> Restorer<'a> {
    pub fn new(db: &'a Database) -> Self {
        Restorer { db }
    }

    /// Checks the backup, then deletes and re-inserts every data table in one
    /// transaction. A constraint failure is `InvalidBackup(BACKUP_DAMAGED)`;
    /// any other SQLite error stays `Sqlite`. Both roll back.
    pub fn replace_all(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        BackupCheck::new(doc).run()?;
        self.write(doc).map_err(StoreError::damaged_if_constraint)
    }

    fn write(&self, doc: &BackupDocument) -> Result<(), StoreError> {
        let tx = self.db.conn().unchecked_transaction()?;
        let writer = BackupWriter::new(&tx);
        writer.clear()?;
        writer.insert(doc)?;
        tx.commit()?;
        Ok(())
    }
}
