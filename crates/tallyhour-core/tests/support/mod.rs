#![allow(dead_code)]

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime};
use tallyhour_core::clockify::{ClockifyRows, ClockifyTable};
use tallyhour_core::constants::MILLIS_PER_MINUTE;
use tallyhour_core::types::clockify::{DateOrder, RowsRead};
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::{EntryId, ProjectId, TagId};
use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::ReportRow;
use tallyhour_core::types::tag::Tag;
use tallyhour_core::types::YearMonth;
use tallyhour_core::zone::{FixedOffsetZone, LocalZone, NamedZone, ZoneCatalog};

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// A time of day.
pub fn t(h: u32, m: u32, s: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, s).unwrap()
}

pub fn ym(year: i32, month: u32) -> YearMonth {
    YearMonth { year, month }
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

/// An archived project, which still counts as existing for an import.
pub fn archived(id: i64, name: &str) -> Project {
    Project {
        archived: true,
        ..project(id, name, "#4C8DFF")
    }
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

pub fn tag(id: i64, name: &str) -> Tag {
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
        end_utc_ms: Some(utc_start + minutes * MILLIS_PER_MINUTE),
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

/// Four report rows over Nov 3-4 2026: two Platform API rows (90 and 60 min,
/// tagged backend), a Meetings row (45 min, tagged team) and an untagged,
/// description-less row without project (15 min).
pub fn sample_rows() -> Vec<ReportRow> {
    vec![
        report_row(
            1,
            "Design review",
            Some((1, "Platform API", "#4C8DFF")),
            &["backend"],
            d(2026, 11, 3),
            90,
        ),
        report_row(
            2,
            "Fix bug",
            Some((1, "Platform API", "#4C8DFF")),
            &["backend"],
            d(2026, 11, 3),
            60,
        ),
        report_row(
            3,
            "Standup",
            Some((2, "Meetings", "#8A949B")),
            &["team"],
            d(2026, 11, 4),
            45,
        ),
        report_row(4, "", None, &[], d(2026, 11, 4), 15),
    ]
}

fn report_row(
    id: i64,
    description: &str,
    project: Option<(i64, &str, &str)>,
    tag_names: &[&str],
    date: NaiveDate,
    minutes: i64,
) -> ReportRow {
    let (project_id, name, color) = match project {
        Some((pid, name, color)) => (Some(ProjectId(pid)), name, color),
        None => (None, "No project", "#8A949B"),
    };
    ReportRow {
        entry_id: EntryId(id),
        description: description.to_string(),
        project_id,
        project_name: name.to_string(),
        project_color: color.to_string(),
        tag_names: tag_names.iter().map(|t| t.to_string()).collect(),
        billable: true,
        date,
        start: NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
        end: NaiveTime::from_hms_opt(10, 0, 0).unwrap(),
        end_date: date,
        minutes,
    }
}

/// November 2026, first to last day.
pub fn nov() -> tallyhour_core::types::Period {
    tallyhour_core::types::Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap()
}

/// Two entries per November 2026 weekday: Platform API at 09:00 UTC, then
/// Meetings right after it. 300 + 130 minutes a day, 300 + 145 on the last
/// weekday, so the month totals exactly 9045 minutes.
pub fn november_entries() -> Vec<TimeEntry> {
    let weekdays: Vec<NaiveDate> = nov()
        .start
        .iter_days()
        .take_while(|day| *day <= nov().end)
        .filter(|day| day.weekday().num_days_from_monday() < 5)
        .collect();
    let last = weekdays.len() - 1;
    let mut entries = Vec::new();
    for (i, day) in weekdays.iter().enumerate() {
        let start = utc(day.year(), day.month(), day.day(), 9, 0);
        let meetings = if i == last { 145 } else { 130 };
        let id = i as i64 * 2 + 1;
        entries.push(entry(id, Some(1), &[1], true, start, 300));
        entries.push(entry(
            id + 1,
            Some(2),
            &[2],
            true,
            start + 300 * MILLIS_PER_MINUTE,
            meetings,
        ));
    }
    entries
}

/// A test zone with one offset change at `switch_utc_ms`, like a DST night.
pub struct TestZone {
    switch_utc_ms: i64,
    before_minutes: i64,
    after_minutes: i64,
}

impl TestZone {
    /// UTC, then UTC+1 from 2026-03-29 02:00 UTC: local 02:00 to 03:00 that
    /// night does not exist (spring forward).
    pub fn gap() -> TestZone {
        TestZone {
            switch_utc_ms: utc(2026, 3, 29, 2, 0),
            before_minutes: 0,
            after_minutes: 60,
        }
    }

    /// UTC+1, then UTC from 2026-10-25 01:00 UTC: local 01:00 to 02:00 that
    /// night happens twice (fall back).
    pub fn fold() -> TestZone {
        TestZone {
            switch_utc_ms: utc(2026, 10, 25, 1, 0),
            before_minutes: 60,
            after_minutes: 0,
        }
    }

    /// The instant `local` names before the switch, if it is before the switch.
    fn before(&self, local: NaiveDateTime) -> Option<i64> {
        let at = local.and_utc().timestamp_millis() - self.before_minutes * MILLIS_PER_MINUTE;
        (at < self.switch_utc_ms).then_some(at)
    }

    /// The instant `local` names after the switch, if it is after the switch.
    fn after(&self, local: NaiveDateTime) -> Option<i64> {
        let at = local.and_utc().timestamp_millis() - self.after_minutes * MILLIS_PER_MINUTE;
        (at >= self.switch_utc_ms).then_some(at)
    }
}

impl LocalZone for TestZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        let minutes = if utc_ms < self.switch_utc_ms {
            self.before_minutes
        } else {
            self.after_minutes
        };
        FixedOffsetZone::utc().local(utc_ms + minutes * MILLIS_PER_MINUTE)
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        self.before(local).or(self.after(local))
    }

    fn is_ambiguous(&self, local: NaiveDateTime) -> bool {
        self.before(local).is_some() && self.after(local).is_some()
    }
}

/// The checked-in Clockify report files, one shared copy of each.
pub struct ClockifyFixture;

impl ClockifyFixture {
    pub const US: &'static [u8] = include_bytes!("../fixtures/clockify/us_12h_bom.csv");
    pub const DMY: &'static [u8] = include_bytes!("../fixtures/clockify/dmy_24h.csv");
    pub const ISO: &'static [u8] = include_bytes!("../fixtures/clockify/iso.csv");
    pub const AMBIGUOUS: &'static [u8] = include_bytes!("../fixtures/clockify/ambiguous.csv");
    pub const MIXED: &'static [u8] = include_bytes!("../fixtures/clockify/mixed.csv");
    pub const IMPOSSIBLE_DATE_ROW: &'static [u8] =
        include_bytes!("../fixtures/clockify/impossible_date_row.csv");
    pub const MISSING_COLUMN: &'static [u8] =
        include_bytes!("../fixtures/clockify/missing_column.csv");
    pub const HEADER_ONLY: &'static [u8] = include_bytes!("../fixtures/clockify/header_only.csv");
    pub const LF_QUOTED_BLANK: &'static [u8] =
        include_bytes!("../fixtures/clockify/lf_quoted_blank.csv");
    pub const CRLF_QUOTED_BLANK: &'static [u8] =
        include_bytes!("../fixtures/clockify/crlf_quoted_blank.csv");
    pub const SKIP_REASONS: &'static [u8] = include_bytes!("../fixtures/clockify/skip_reasons.csv");
    pub const DST_GAP: &'static [u8] = include_bytes!("../fixtures/clockify/dst_gap.csv");
    pub const SKIP_ORDER: &'static [u8] = include_bytes!("../fixtures/clockify/skip_order.csv");
    pub const DST_FOLD: &'static [u8] = include_bytes!("../fixtures/clockify/dst_fold.csv");
    pub const PLAN_ROWS: &'static [u8] = include_bytes!("../fixtures/clockify/plan_rows.csv");
    pub const ISO_WITH_DAY_FIRST: &'static [u8] =
        b"Start Date,Start Time,End Date,End Time\n2026-11-03,09:00,25/11/2026,10:00\n";
    pub const ISO_WITH_MONTH_FIRST: &'static [u8] =
        b"Start Date,Start Time,End Date,End Time\n2026-11-03,09:00,11/25/2026,10:00\n";
    pub const ISO_WITH_EITHER_ORDER: &'static [u8] =
        b"Start Date,Start Time,End Date,End Time\n2026-11-03,09:00,03/04/2026,10:00\n";
    pub const EMPTY: &'static [u8] = b"";
    pub const LOOSE_HEADERS: &'static [u8] =
        b" start date ,START TIME,End Date,end time\n11/03/2026,09:00,11/03/2026,10:00\n";
    pub const NOT_UTF8: &'static [u8] =
        b"Start Date,Start Time,End Date,End Time\n\xff\xfe,1,2,3\n";

    /// The rows of a fixture file read in one date order and zone.
    pub fn rows(bytes: &[u8], order: DateOrder, zone: &dyn LocalZone) -> RowsRead {
        ClockifyRows::read(&ClockifyTable::read(bytes).unwrap(), order, zone)
    }
}

/// Named-zone lookups for zone tests.
pub struct Zones;

impl Zones {
    pub fn named(name: &str) -> NamedZone {
        NamedZone::parse(name).expect("known zone")
    }

    /// The picker label of `name` at 2026-12-01.
    pub fn label_in_december(name: &str) -> String {
        ZoneCatalog::options(utc(2026, 12, 1, 0, 0))
            .into_iter()
            .find(|option| option.name == name)
            .expect("zone is listed")
            .label
    }
}
