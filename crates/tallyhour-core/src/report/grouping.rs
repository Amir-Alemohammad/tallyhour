use std::collections::HashMap;

use chrono::Datelike;
use rust_decimal::Decimal;

use crate::constants::{
    MONTH_ABBREVIATIONS, NO_DESCRIPTION_LABEL, NO_PROJECT_KEY, NO_TAG_LABEL, WEEKDAY_ABBREVIATIONS,
};
use crate::types::report::{Group, GroupBy, ReportRow};

/// Sums report rows into the groups shown in tables and exports.
pub struct Grouper;

impl Grouper {
    /// Groups `rows` by `by`. Day groups are chronological; the others are
    /// ordered by minutes descending, then name.
    pub fn group(rows: &[ReportRow], by: GroupBy) -> Vec<Group> {
        let total: i64 = rows.iter().map(|row| row.minutes).sum();
        let mut groups = Self::accumulate(rows, by);
        for group in &mut groups {
            group.share = Self::share(group.minutes, total);
        }
        Self::sort(&mut groups, by);
        groups
    }

    /// The keys of the groups `row` counts toward (several for tag grouping).
    pub fn keys(row: &ReportRow, by: GroupBy) -> Vec<String> {
        Self::seeds(row, by)
            .into_iter()
            .map(|seed| seed.key)
            .collect()
    }

    fn accumulate(rows: &[ReportRow], by: GroupBy) -> Vec<Group> {
        let mut index: HashMap<String, usize> = HashMap::new();
        let mut groups: Vec<Group> = Vec::new();
        for row in rows {
            for seed in Self::seeds(row, by) {
                let slot = *index.entry(seed.key.clone()).or_insert_with(|| {
                    groups.push(seed);
                    groups.len() - 1
                });
                groups[slot].minutes += row.minutes;
                groups[slot].entry_count += 1;
            }
        }
        groups
    }

    fn seeds(row: &ReportRow, by: GroupBy) -> Vec<Group> {
        match by {
            GroupBy::Project => vec![Self::project_seed(row)],
            GroupBy::Tag => Self::tag_seeds(row),
            GroupBy::Day => vec![Self::day_seed(row)],
            GroupBy::Description => vec![Self::description_seed(row)],
        }
    }

    fn project_seed(row: &ReportRow) -> Group {
        let key = row
            .project_id
            .map_or(NO_PROJECT_KEY.to_string(), |id| id.0.to_string());
        Self::seed(
            key,
            row.project_name.clone(),
            Some(row.project_color.clone()),
            None,
        )
    }

    fn tag_seeds(row: &ReportRow) -> Vec<Group> {
        if row.tag_names.is_empty() {
            return vec![Self::seed(
                NO_TAG_LABEL.to_string(),
                NO_TAG_LABEL.to_string(),
                None,
                None,
            )];
        }
        row.tag_names
            .iter()
            .map(|name| Self::seed(name.clone(), name.clone(), None, None))
            .collect()
    }

    fn day_seed(row: &ReportRow) -> Group {
        let weekday = WEEKDAY_ABBREVIATIONS[row.date.weekday().num_days_from_monday() as usize];
        let month = MONTH_ABBREVIATIONS[row.date.month0() as usize];
        let name = format!("{weekday}, {month} {}", row.date.day());
        Self::seed(row.date.format("%Y-%m-%d").to_string(), name, None, None)
    }

    fn description_seed(row: &ReportRow) -> Group {
        let name = if row.description.is_empty() {
            NO_DESCRIPTION_LABEL.to_string()
        } else {
            row.description.clone()
        };
        Self::seed(
            name.clone(),
            name,
            Some(row.project_color.clone()),
            Some(row.project_name.clone()),
        )
    }

    fn seed(key: String, name: String, color: Option<String>, subtitle: Option<String>) -> Group {
        Group {
            key,
            name,
            color,
            subtitle,
            minutes: 0,
            entry_count: 0,
            share: Decimal::ZERO,
        }
    }

    fn share(minutes: i64, total: i64) -> Decimal {
        if total == 0 {
            return Decimal::ZERO;
        }
        Decimal::from(minutes) / Decimal::from(total)
    }

    fn sort(groups: &mut [Group], by: GroupBy) {
        match by {
            GroupBy::Day => groups.sort_by(|a, b| a.key.cmp(&b.key)),
            _ => groups.sort_by(|a, b| b.minutes.cmp(&a.minutes).then_with(|| a.name.cmp(&b.name))),
        }
    }
}
