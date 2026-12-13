#![allow(dead_code)]

use chrono::{NaiveDate, NaiveDateTime};
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::{EntryId, ProjectId, TagId};
use tallyhour_core::types::project::Project;
use tallyhour_core::types::tag::Tag;

const MS_PER_MINUTE: i64 = 60_000;

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// UTC epoch milliseconds for a calendar time.
pub fn utc(y: i32, m: u32, day: u32, h: u32, min: u32) -> i64 {
    let at: NaiveDateTime = d(y, m, day).and_hms_opt(h, min, 0).unwrap();
    at.and_utc().timestamp_millis()
}

pub fn projects() -> Vec<Project> {
    vec![
        project(1, "Platform API", "#4C8DFF"),
        project(2, "Meetings", "#8A949B"),
    ]
}

fn project(id: i64, name: &str, color: &str) -> Project {
    Project {
        id: ProjectId(id),
        name: name.to_string(),
        color: color.to_string(),
        billable_default: true,
        estimate_minutes: None,
        archived: false,
    }
}

pub fn tags() -> Vec<Tag> {
    vec![tag(1, "backend"), tag(2, "team")]
}

fn tag(id: i64, name: &str) -> Tag {
    Tag {
        id: TagId(id),
        name: name.to_string(),
    }
}

/// A finished entry lasting `minutes`.
pub fn entry(
    id: i64,
    project: Option<i64>,
    tag_ids: &[i64],
    billable: bool,
    utc_start: i64,
    minutes: i64,
) -> TimeEntry {
    TimeEntry {
        end_utc_ms: Some(utc_start + minutes * MS_PER_MINUTE),
        ..open_entry(id, project, tag_ids, billable, utc_start)
    }
}

/// An entry that is still running.
pub fn running(id: i64, project: Option<i64>, utc_start: i64) -> TimeEntry {
    open_entry(id, project, &[], true, utc_start)
}

fn open_entry(
    id: i64,
    project: Option<i64>,
    tag_ids: &[i64],
    billable: bool,
    utc_start: i64,
) -> TimeEntry {
    TimeEntry {
        id: EntryId(id),
        description: format!("entry {id}"),
        project_id: project.map(ProjectId),
        billable,
        tag_ids: tag_ids.iter().copied().map(TagId).collect(),
        start_utc_ms: utc_start,
        end_utc_ms: None,
    }
}
