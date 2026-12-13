use chrono::NaiveDate;

use super::clockify::{ClockStyle, SkippedRow};
use super::ids::{ProjectId, TagId};
use super::project::Project;
use super::tag::Tag;

/// What makes two entries the same for an import (named apart from the app's
/// `EntryKey { id, start_ms }`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportKey {
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    pub description: String,
}

/// A project or tag that exists, or the index of a new one in
/// `ImportPlan::new_projects` / `ImportPlan::new_tags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogRef<Id> {
    Existing(Id),
    New(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedEntry {
    pub description: String,
    pub project: Option<CatalogRef<ProjectId>>,
    pub tags: Vec<CatalogRef<TagId>>,
    pub billable: bool,
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
}

/// The projects (archived included) and tags already in the database.
#[derive(Debug, Clone, Copy)]
pub struct ImportCatalog<'a> {
    pub projects: &'a [Project],
    pub tags: &'a [Tag],
}

/// What an import will write, and what it leaves out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportPlan {
    pub entries: Vec<PlannedEntry>,
    pub new_projects: Vec<String>,
    pub new_tags: Vec<String>,
    pub duplicates: usize,
    pub skipped: Vec<SkippedRow>,
    pub row_count: usize,
    pub clock: ClockStyle,
    pub first_date: Option<NaiveDate>,
    pub last_date: Option<NaiveDate>,
}
