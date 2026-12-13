use chrono::{NaiveDate, NaiveTime};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::entry::TimeEntry;
use super::ids::{EntryId, ProjectId, TagId};
use super::pay::PayBreakdown;
use super::project::Project;
use super::tag::Tag;
use super::{Period, Settings};
use crate::required::RequiredHours;
use crate::zone::LocalZone;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectFilter {
    Any,
    Only(ProjectId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TagFilter {
    Any,
    Only(TagId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BillableFilter {
    Any,
    Yes,
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReportFilter {
    pub project: ProjectFilter,
    pub tag: TagFilter,
    pub billable: BillableFilter,
}

impl Default for ReportFilter {
    fn default() -> Self {
        ReportFilter {
            project: ProjectFilter::Any,
            tag: TagFilter::Any,
            billable: BillableFilter::Any,
        }
    }
}

impl ReportFilter {
    pub fn matches(&self, entry: &TimeEntry) -> bool {
        self.matches_project(entry) && self.matches_tag(entry) && self.matches_billable(entry)
    }

    fn matches_project(&self, entry: &TimeEntry) -> bool {
        match self.project {
            ProjectFilter::Any => true,
            ProjectFilter::Only(id) => entry.project_id == Some(id),
        }
    }

    fn matches_tag(&self, entry: &TimeEntry) -> bool {
        match self.tag {
            TagFilter::Any => true,
            TagFilter::Only(id) => entry.tag_ids.contains(&id),
        }
    }

    fn matches_billable(&self, entry: &TimeEntry) -> bool {
        match self.billable {
            BillableFilter::Any => true,
            BillableFilter::Yes => entry.billable,
            BillableFilter::No => !entry.billable,
        }
    }
}

/// One finished entry, resolved for reports, salary and exports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportRow {
    pub entry_id: EntryId,
    pub description: String,
    pub project_id: Option<ProjectId>,
    pub project_name: String,
    pub project_color: String,
    pub tag_names: Vec<String>,
    pub billable: bool,
    pub date: NaiveDate,
    pub start: NaiveTime,
    pub end: NaiveTime,
    /// The local date of the real end, which can be after `date`.
    pub end_date: NaiveDate,
    pub minutes: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum GroupBy {
    Project,
    Tag,
    Day,
    Description,
}

/// One line of a grouped report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub key: String,
    pub name: String,
    pub color: Option<String>,
    pub subtitle: Option<String>,
    pub minutes: i64,
    pub entry_count: u32,
    /// This group's minutes divided by the total minutes of all rows.
    pub share: Decimal,
}

/// One Monday-to-Sunday column of the weekly matrix, clipped to the period.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeekColumn {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyRow {
    pub group: Group,
    /// Minutes per column, in column order.
    pub cells: Vec<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeeklyMatrix {
    pub columns: Vec<WeekColumn>,
    pub rows: Vec<WeeklyRow>,
    pub totals: Vec<i64>,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartBucket {
    pub label: String,
    pub minutes: i64,
    pub target_minutes: Decimal,
    pub weekend: bool,
    pub met: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartSeries {
    pub daily: bool,
    pub buckets: Vec<ChartBucket>,
    pub target_line_minutes: Decimal,
    pub max_minutes: Decimal,
}

/// Everything a report is built from. Borrows the caller's data.
pub struct ReportInput<'a> {
    pub entries: &'a [TimeEntry],
    pub projects: &'a [Project],
    pub tags: &'a [Tag],
    pub settings: &'a Settings,
    pub required: &'a RequiredHours,
    pub period: Period,
    pub filter: ReportFilter,
    pub group_by: GroupBy,
    pub zone: &'a dyn LocalZone,
}

/// The assembled report the Reports screen and exports consume.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub period: Period,
    pub filter: ReportFilter,
    pub group_by: GroupBy,
    pub rows: Vec<ReportRow>,
    pub worked_minutes: i64,
    /// Worked minutes at the effective rate: the group table's total Value.
    pub worked_value: Decimal,
    pub pay: PayBreakdown,
    pub groups: Vec<Group>,
    /// Each group's pay value, parallel to `groups`.
    pub group_values: Vec<Decimal>,
    pub weekly: WeeklyMatrix,
    pub chart: ChartSeries,
}
