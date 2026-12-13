use tallyhour_core::types::entry::EntryDraft;
use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::import_plan::{CatalogRef, ImportPlan, PlannedEntry};

use crate::constants::{IMPORT_COLOR_MISSING, IMPORT_DEFAULT_BILLABLE};
use crate::database::Database;
use crate::error::StoreError;
use crate::repos::entries::EntryRepo;
use crate::repos::projects::ProjectRepo;
use crate::repos::tags::TagRepo;
use crate::types::import_counts::ImportCounts;

/// Writes an import plan: new projects, new tags and every planned entry.
pub struct ImportRepo<'a> {
    db: &'a Database,
}

impl<'a> ImportRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        ImportRepo { db }
    }

    /// The plan is trusted: every planned entry already has `end > start`.
    ///
    /// One transaction: `colors[i]` colors `plan.new_projects[i]`. Any error
    /// drops the transaction, so nothing is written.
    pub fn apply(&self, plan: &ImportPlan, colors: &[&str]) -> Result<ImportCounts, StoreError> {
        if colors.len() < plan.new_projects.len() {
            return Err(StoreError::InvalidEntry(IMPORT_COLOR_MISSING.to_string()));
        }
        let tx = self.db.conn().unchecked_transaction()?;
        let projects = self.create_projects(&plan.new_projects, colors)?;
        let tags = self.create_tags(&plan.new_tags)?;
        for entry in &plan.entries {
            let draft = Self::draft(entry, &projects, &tags)?;
            EntryRepo::insert(&tx, &draft, Some(entry.end_utc_ms))?;
        }
        tx.commit()?;
        Ok(ImportCounts {
            entries: plan.entries.len(),
            projects: projects.len(),
            tags: tags.len(),
        })
    }

    /// New projects are billable by default and have no estimate.
    fn create_projects(
        &self,
        names: &[String],
        colors: &[&str],
    ) -> Result<Vec<ProjectId>, StoreError> {
        let repo = ProjectRepo::new(self.db);
        names
            .iter()
            .zip(colors)
            .map(|(name, color)| {
                repo.create(name, color, IMPORT_DEFAULT_BILLABLE, None)
                    .map(|project| project.id)
            })
            .collect()
    }

    fn create_tags(&self, names: &[String]) -> Result<Vec<TagId>, StoreError> {
        let repo = TagRepo::new(self.db);
        names
            .iter()
            .map(|name| repo.create(name).map(|tag| tag.id))
            .collect()
    }

    fn draft(
        entry: &PlannedEntry,
        projects: &[ProjectId],
        tags: &[TagId],
    ) -> Result<EntryDraft, StoreError> {
        Ok(EntryDraft {
            description: entry.description.clone(),
            project_id: entry
                .project
                .map(|project| Self::resolve(project, projects))
                .transpose()?,
            billable: entry.billable,
            tag_ids: entry
                .tags
                .iter()
                .map(|tag| Self::resolve(*tag, tags))
                .collect::<Result<_, _>>()?,
            start_utc_ms: entry.start_utc_ms,
            end_utc_ms: Some(entry.end_utc_ms),
        })
    }

    /// The id of an existing item, or of the item created at a `New` index.
    fn resolve<Id: Copy>(reference: CatalogRef<Id>, created: &[Id]) -> Result<Id, StoreError> {
        match reference {
            CatalogRef::Existing(id) => Ok(id),
            CatalogRef::New(index) => created.get(index).copied().ok_or(StoreError::NotFound),
        }
    }
}
