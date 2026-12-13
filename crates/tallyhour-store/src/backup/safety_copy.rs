use std::fs::{self, OpenOptions};
use std::io::{Error, ErrorKind};
use std::path::Path;

use crate::database::Database;
use crate::error::StoreError;

/// A full copy of the database, written before a restore replaces it.
pub struct SafetyCopy;

impl SafetyCopy {
    /// Claims `target` with an exclusive create, so an existing file (even an
    /// empty one) is refused with `Io(AlreadyExists)` and never overwritten,
    /// then fills it with `VACUUM INTO`. A failed copy removes the claimed file.
    pub fn write(db: &Database, target: &Path) -> Result<(), StoreError> {
        let path = target
            .to_str()
            .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "path is not UTF-8"))?;
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)?;
        if let Err(error) = db.conn().execute("VACUUM INTO ?1", [path]) {
            let _ = fs::remove_file(target);
            return Err(error.into());
        }
        Ok(())
    }
}
