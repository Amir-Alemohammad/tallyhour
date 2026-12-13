use tallyhour_core::labels::DateLabels;
use tallyhour_core::zone::LocalZone;

use super::FigureFormat;
use crate::constants::{
    RESTORE_DONE_PREFIX, RESTORE_FIGURE_DATES, RESTORE_FIGURE_ENTRIES, RESTORE_FIGURE_MADE,
    RESTORE_FIGURE_OVERRIDES, RESTORE_FIGURE_PROJECTS, RESTORE_FIGURE_RUNNING, RESTORE_FIGURE_TAGS,
    RESTORE_MADE_TIME, RESTORE_NO, RESTORE_WARNING_PREFIX, RESTORE_WARNING_SUFFIX, RESTORE_YES,
};
use crate::types::{FigureRow, RestoreDone, RestorePreview, StagedBackup};

/// The restore dialog and its done toast, all copy built here.
pub struct RestoreMapper;

impl RestoreMapper {
    /// What the staged backup holds, and the warning naming the `current_entries` it replaces.
    pub fn preview(
        staged: &StagedBackup,
        current_entries: i64,
        zone: &dyn LocalZone,
    ) -> RestorePreview {
        RestorePreview {
            file_name: staged.file_name.clone(),
            figures: Self::figures(staged, zone),
            warning: format!(
                "{RESTORE_WARNING_PREFIX}{}{RESTORE_WARNING_SUFFIX}",
                FigureFormat::entries(current_entries.max(0) as usize)
            ),
        }
    }

    /// `Backup restored. The old data was saved as <copy_name>`.
    pub fn done(copy_name: &str) -> RestoreDone {
        RestoreDone {
            safety_copy: copy_name.to_string(),
            message: format!("{RESTORE_DONE_PREFIX}{copy_name}"),
        }
    }

    /// In dialog order; `Dates` is left out when the backup has no entries.
    fn figures(staged: &StagedBackup, zone: &dyn LocalZone) -> Vec<FigureRow> {
        let doc = &staged.doc;
        let mut figures = vec![
            FigureFormat::row(RESTORE_FIGURE_MADE, Self::made(doc.created_at_utc_ms, zone)),
            FigureFormat::count_row(RESTORE_FIGURE_ENTRIES, doc.entries.len()),
            FigureFormat::count_row(RESTORE_FIGURE_PROJECTS, doc.projects.len()),
            FigureFormat::count_row(RESTORE_FIGURE_TAGS, doc.tags.len()),
            FigureFormat::count_row(RESTORE_FIGURE_OVERRIDES, doc.month_overrides.len()),
        ];
        figures.extend(
            Self::dates(staged, zone).map(|dates| FigureFormat::row(RESTORE_FIGURE_DATES, dates)),
        );
        let running = doc.entries.iter().any(|entry| entry.end_utc.is_none());
        let running = if running { RESTORE_YES } else { RESTORE_NO };
        figures.push(FigureFormat::row(
            RESTORE_FIGURE_RUNNING,
            running.to_string(),
        ));
        figures
    }

    /// `Dec 13, 2026 10:15`, in `zone`.
    fn made(utc_ms: i64, zone: &dyn LocalZone) -> String {
        let local = zone.local(utc_ms);
        format!(
            "{} {}",
            DateLabels::full_date(local.date()),
            local.format(RESTORE_MADE_TIME)
        )
    }

    /// The range of the entries' local start dates.
    fn dates(staged: &StagedBackup, zone: &dyn LocalZone) -> Option<String> {
        let starts = || {
            staged
                .doc
                .entries
                .iter()
                .map(|entry| zone.local(entry.start_utc).date())
        };
        FigureFormat::dates(starts().min(), starts().max())
    }
}
