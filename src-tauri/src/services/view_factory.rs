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

    pub fn mapper(&self) -> EntryViewMapper<'_> {
        EntryViewMapper::new(&self.lookup, self.zone)
    }
}
