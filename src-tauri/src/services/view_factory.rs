use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;

use crate::errors::AppError;
use crate::types::EntryView;
use crate::views::{CatalogLookup, EntryViewMapper};

/// Loads the catalog once and maps stored entries to views.
pub(super) struct ViewFactory<'a> {
    lookup: CatalogLookup,
    zone: &'a dyn LocalZone,
}

impl<'a> ViewFactory<'a> {
    pub fn load(db: &Database, zone: &'a dyn LocalZone) -> Result<ViewFactory<'a>, AppError> {
        Ok(ViewFactory {
            lookup: CatalogLookup::load(db)?,
            zone,
        })
    }

    pub fn view(&self, entry: &TimeEntry) -> EntryView {
        self.mapper().map(entry)
    }

    /// Loads the catalog and maps one entry.
    pub fn view_of(
        db: &Database,
        zone: &'a dyn LocalZone,
        entry: &TimeEntry,
    ) -> Result<EntryView, AppError> {
        Ok(Self::load(db, zone)?.view(entry))
    }

    /// As `view_of`, passing `None` through without loading the catalog.
    pub fn view_of_option(
        db: &Database,
        zone: &'a dyn LocalZone,
        entry: Option<&TimeEntry>,
    ) -> Result<Option<EntryView>, AppError> {
        entry
            .map(|entry| Self::view_of(db, zone, entry))
            .transpose()
    }

    pub fn mapper(&self) -> EntryViewMapper<'_> {
        EntryViewMapper::new(&self.lookup, self.zone)
    }
}
