//! Builds the view models the UI renders from stored entries.

mod catalog_lookup;
mod entry_view_mapper;
mod recent_builder;
mod recent_window;

pub use catalog_lookup::CatalogLookup;
pub use entry_view_mapper::EntryViewMapper;
pub use recent_builder::RecentEntriesBuilder;
pub use recent_window::RecentWindow;
