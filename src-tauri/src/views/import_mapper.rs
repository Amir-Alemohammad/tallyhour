use tallyhour_core::constants::SPAN_SKIPPED_TIME;
use tallyhour_core::types::clockify::{ClockStyle, DateOrder, SkipReason, SkippedRow};
use tallyhour_core::types::import_plan::ImportPlan;
use tallyhour_store::types::import_counts::ImportCounts;

use super::FigureFormat;
use crate::constants::{
    IMPORT_BUTTON, IMPORT_DONE_PREFIX, IMPORT_DONE_SOURCE, IMPORT_FIGURE_DATES,
    IMPORT_FIGURE_EXISTING, IMPORT_FIGURE_FORMAT, IMPORT_FIGURE_NEW_ENTRIES,
    IMPORT_FIGURE_NEW_PROJECTS, IMPORT_FIGURE_NEW_TAGS, IMPORT_FIGURE_ROWS, IMPORT_FIGURE_SKIPPED,
    IMPORT_FORMAT_12_HOUR, IMPORT_FORMAT_24_HOUR, IMPORT_FORMAT_DAY_FIRST,
    IMPORT_FORMAT_MONTH_FIRST, IMPORT_FORMAT_YEAR_FIRST, IMPORT_LINE_PREFIX, IMPORT_LINE_SEPARATOR,
    IMPORT_NEW_PROJECT, IMPORT_NEW_PROJECTS, IMPORT_NEW_TAG, IMPORT_NEW_TAGS, IMPORT_NOTHING_NEW,
    IMPORT_SKIPPED_SHOWN, IMPORT_SKIP_BAD_BILLABLE, IMPORT_SKIP_BAD_DATE, IMPORT_SKIP_BAD_TIME,
    IMPORT_SKIP_END_NOT_AFTER_START, IMPORT_SKIP_NO_END, IMPORT_SKIP_REPEATED_HOUR,
    SUBTITLE_SEPARATOR,
};
use crate::types::{FigureRow, ImportDone, ImportPreview};

/// The import dialog and its done toast, all copy built here.
pub struct ImportMapper;

impl ImportMapper {
    /// What importing `plan` read in `order` will do.
    pub fn preview(file_name: &str, order: DateOrder, plan: &ImportPlan) -> ImportPreview {
        let shown = plan.skipped.len().min(IMPORT_SKIPPED_SHOWN);
        ImportPreview {
            file_name: file_name.to_string(),
            date_order: Some(order),
            order_sample: None,
            figures: Self::figures(order, plan),
            new_projects: plan.new_projects.clone(),
            new_tags: plan.new_tags.clone(),
            skipped_lines: plan.skipped[..shown].iter().map(Self::skip_line).collect(),
            skipped_more: (plan.skipped.len() - shown) as u32,
            import_label: Self::import_label(plan.entries.len()),
            can_import: !plan.entries.is_empty(),
        }
    }

    /// The question asked before anything else when the date order is unknown.
    pub fn asking(file_name: &str, sample: Option<String>) -> ImportPreview {
        ImportPreview {
            file_name: file_name.to_string(),
            date_order: None,
            order_sample: sample,
            figures: Vec::new(),
            new_projects: Vec::new(),
            new_tags: Vec::new(),
            skipped_lines: Vec::new(),
            skipped_more: 0,
            import_label: IMPORT_BUTTON.to_string(),
            can_import: false,
        }
    }

    /// `Imported 2 entries from Clockify · 1 new project · 2 new tags`; a zero count is left out.
    pub fn done(counts: &ImportCounts) -> ImportDone {
        let mut message = format!(
            "{IMPORT_DONE_PREFIX}{}{IMPORT_DONE_SOURCE}",
            FigureFormat::entries(counts.entries)
        );
        let extras = [
            (counts.projects, IMPORT_NEW_PROJECT, IMPORT_NEW_PROJECTS),
            (counts.tags, IMPORT_NEW_TAG, IMPORT_NEW_TAGS),
        ];
        for (count, singular, plural) in extras.into_iter().filter(|(count, ..)| *count > 0) {
            message.push_str(SUBTITLE_SEPARATOR);
            message.push_str(&FigureFormat::counted(count, singular, plural));
        }
        ImportDone {
            entries: counts.entries as u32,
            message,
        }
    }

    /// In dialog order; `Dates` is left out when nothing is importable.
    fn figures(order: DateOrder, plan: &ImportPlan) -> Vec<FigureRow> {
        let mut figures = vec![
            FigureFormat::row(IMPORT_FIGURE_FORMAT, Self::format(order, plan.clock)),
            Self::count_row(IMPORT_FIGURE_ROWS, plan.row_count),
        ];
        figures.extend(
            FigureFormat::dates(plan.first_date, plan.last_date)
                .map(|dates| FigureFormat::row(IMPORT_FIGURE_DATES, dates)),
        );
        figures.extend([
            Self::count_row(IMPORT_FIGURE_NEW_ENTRIES, plan.entries.len()),
            Self::count_row(IMPORT_FIGURE_EXISTING, plan.duplicates),
            Self::count_row(IMPORT_FIGURE_SKIPPED, plan.skipped.len()),
            Self::count_row(IMPORT_FIGURE_NEW_PROJECTS, plan.new_projects.len()),
            Self::count_row(IMPORT_FIGURE_NEW_TAGS, plan.new_tags.len()),
        ]);
        figures
    }

    fn count_row(label: &str, count: usize) -> FigureRow {
        FigureFormat::row(label, FigureFormat::count(count))
    }

    /// `MM/DD/YYYY · 12-hour`.
    fn format(order: DateOrder, clock: ClockStyle) -> String {
        let order = match order {
            DateOrder::DayFirst => IMPORT_FORMAT_DAY_FIRST,
            DateOrder::MonthFirst => IMPORT_FORMAT_MONTH_FIRST,
            DateOrder::YearFirst => IMPORT_FORMAT_YEAR_FIRST,
        };
        let clock = match clock {
            ClockStyle::H24 => IMPORT_FORMAT_24_HOUR,
            ClockStyle::H12 => IMPORT_FORMAT_12_HOUR,
        };
        format!("{order}{SUBTITLE_SEPARATOR}{clock}")
    }

    /// `Line 5: the end is not after the start`.
    fn skip_line(skipped: &SkippedRow) -> String {
        format!(
            "{IMPORT_LINE_PREFIX}{}{IMPORT_LINE_SEPARATOR}{}",
            skipped.line,
            Self::skip_reason(skipped.reason)
        )
    }

    fn skip_reason(reason: SkipReason) -> &'static str {
        match reason {
            SkipReason::BadDate => IMPORT_SKIP_BAD_DATE,
            SkipReason::BadTime => IMPORT_SKIP_BAD_TIME,
            SkipReason::NoEnd => IMPORT_SKIP_NO_END,
            SkipReason::EndNotAfterStart => IMPORT_SKIP_END_NOT_AFTER_START,
            SkipReason::SkippedLocalTime => SPAN_SKIPPED_TIME,
            SkipReason::AmbiguousLocalTime => IMPORT_SKIP_REPEATED_HOUR,
            SkipReason::BadBillable => IMPORT_SKIP_BAD_BILLABLE,
        }
    }

    /// `Import 2 entries`, `Import 1 entry`, or `Nothing new to import`.
    fn import_label(entries: usize) -> String {
        if entries == 0 {
            return IMPORT_NOTHING_NEW.to_string();
        }
        format!("{IMPORT_BUTTON} {}", FigureFormat::entries(entries))
    }
}
