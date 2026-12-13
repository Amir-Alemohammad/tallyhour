use std::collections::HashSet;

use tallyhour_core::color::HexColor;
use tallyhour_core::name_key::NameKey;
use tallyhour_core::types::{Settings, YearMonth};

use crate::constants::SETTINGS_KEY_APP;
use crate::error::StoreError;
use crate::types::backup::{BackupDocument, BackupMonthOverride, BackupProject, BackupTag};

/// The rules a backup must pass, at pick time and again before anything is
/// deleted, for the values the database's own constraints do not check. Any
/// failure is `InvalidBackup(BACKUP_DAMAGED)`.
pub struct BackupCheck<'d> {
    doc: &'d BackupDocument,
}

impl<'d> BackupCheck<'d> {
    pub fn new(doc: &'d BackupDocument) -> Self {
        BackupCheck { doc }
    }

    pub fn run(&self) -> Result<(), StoreError> {
        let valid = self.header_is_valid()
            && self.doc.projects.iter().all(Self::project_is_valid)
            && self.doc.tags.iter().all(Self::tag_is_valid)
            && Self::names_are_unique(self.doc.projects.iter().map(|project| &project.name))
            && Self::names_are_unique(self.doc.tags.iter().map(|tag| &tag.name))
            && self.doc.month_overrides.iter().all(Self::override_is_valid)
            && self.app_settings_are_valid();
        if valid {
            Ok(())
        } else {
            Err(StoreError::damaged_backup())
        }
    }

    /// Schema and database versions start at 1; newer ones were refused on parse.
    fn header_is_valid(&self) -> bool {
        self.doc.schema >= 1 && self.doc.db_version >= 1
    }

    /// The estimate, when set, is never negative.
    fn project_is_valid(project: &BackupProject) -> bool {
        Self::name_is_valid(&project.name)
            && HexColor::is_valid(&project.color)
            && project.estimate_minutes.is_none_or(|minutes| minutes >= 0)
    }

    fn tag_is_valid(tag: &BackupTag) -> bool {
        Self::name_is_valid(&tag.name)
    }

    /// No two names share a `NameKey`, the rule the app keeps when it creates them.
    fn names_are_unique<'n>(mut names: impl Iterator<Item = &'n String>) -> bool {
        let mut seen = HashSet::new();
        names.all(|name| seen.insert(NameKey::of(name)))
    }

    fn override_is_valid(month: &BackupMonthOverride) -> bool {
        month.year_month.parse::<YearMonth>().is_ok()
    }

    /// Every `app` row deserializes into `Settings` and passes `validate()`.
    fn app_settings_are_valid(&self) -> bool {
        self.doc
            .settings
            .iter()
            .filter(|setting| setting.key == SETTINGS_KEY_APP)
            .all(|setting| {
                serde_json::from_str::<Settings>(&setting.value)
                    .is_ok_and(|settings| settings.validate().is_ok())
            })
    }

    /// Not blank and stored trimmed, as every form and the import store names.
    fn name_is_valid(name: &str) -> bool {
        !name.is_empty() && name.trim() == name
    }
}
