use chrono::{Datelike, NaiveDate};
use rust_decimal_macros::dec;
use tallyhour_core::constants::MILLIS_PER_MINUTE;
use tallyhour_core::report::builder::ReportBuilder;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::{EntryId, ProjectId, TagId};
use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::{BillableFilter, GroupBy, Report, ReportFilter, ReportInput};
use tallyhour_core::types::tag::Tag;
use tallyhour_core::types::{Currency, Overtime, PayMode, Period, Rounding, Settings};
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_export::constants::CSV_BOM;
use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::pdf::{PageLayout, PdfFonts};
use tallyhour_export::types::{
    AppliedFilters, ExportOptions, LaidPage, ReportKind, StatementInput,
};
use tallyhour_export::writers::{CsvWriter, JsonWriter, XlsxWriter};

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

pub fn utc(y: i32, m: u32, day: u32, h: u32, min: u32) -> i64 {
    d(y, m, day)
        .and_hms_opt(h, min, 0)
        .unwrap()
        .and_utc()
        .timestamp_millis()
}

/// A built November 2026 report plus the settings it was built from.
pub struct Fixture {
    pub report: Report,
    pub settings: Settings,
}

impl Fixture {
    /// The spec example: two entries, 9045 minutes in total.
    pub fn spec() -> Fixture {
        let entries = vec![
            Self::entry(
                1,
                Some(1),
                &[1],
                "Rate limiter, \"v2\"",
                utc(2026, 11, 2, 8, 0),
                4115,
            ),
            Self::entry(2, None, &[], "", utc(2026, 11, 9, 8, 0), 4930),
        ];
        Self::with(Self::spec_settings(), entries)
    }

    /// `n` one-hour entries across November: entry `i` starts on day `1 + i % 30` at 08:00.
    pub fn many_entries(n: i64) -> Fixture {
        Self::many_entries_grouped(n, GroupBy::Project)
    }

    /// `many_entries`, grouped by `group_by`; by description every entry is its own group.
    pub fn many_entries_grouped(n: i64, group_by: GroupBy) -> Fixture {
        let entries = (1..=n)
            .map(|i| {
                let day = 1 + (i % 30) as u32;
                Self::entry(
                    i,
                    None,
                    &[],
                    &format!("Entry {i}"),
                    utc(2026, 11, day, 8, 0),
                    60,
                )
            })
            .collect();
        Self::grouped(Self::spec_settings(), entries, group_by)
    }

    pub fn empty() -> Fixture {
        Self::with(Self::spec_settings(), Vec::new())
    }

    /// The same projects and tags as `spec`, over other settings and entries.
    pub fn with(settings: Settings, entries: Vec<TimeEntry>) -> Fixture {
        Self::grouped(settings, entries, GroupBy::Project)
    }

    pub fn grouped(settings: Settings, entries: Vec<TimeEntry>, group_by: GroupBy) -> Fixture {
        Self::over(
            settings,
            entries,
            group_by,
            Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap(),
        )
    }

    /// One Monday-to-Sunday week per item of `minutes`, from Mon Nov 2 2026: week `i` holds one
    /// entry of `minutes[i]` minutes, none when that is zero.
    pub fn weekly(minutes: &[i64]) -> Fixture {
        Self::weekly_from(d(2026, 11, 2), minutes)
    }

    /// The first Monday of `month` in `year`.
    pub fn first_monday(year: i32, month: u32) -> NaiveDate {
        let first = d(year, month, 1);
        first + chrono::Duration::days(i64::from(7 - first.weekday().num_days_from_monday()) % 7)
    }

    /// Like `weekly`, from the Monday `first`.
    pub fn weekly_from(first: NaiveDate, minutes: &[i64]) -> Fixture {
        let last = first + chrono::Duration::days(7 * minutes.len() as i64 - 1);
        let entries = minutes
            .iter()
            .enumerate()
            .filter(|(_, &worked)| worked > 0)
            .map(|(week, &worked)| {
                let day = first + chrono::Duration::days(7 * week as i64);
                Self::entry(
                    week as i64 + 1,
                    None,
                    &[],
                    "Week",
                    utc(day.year(), day.month(), day.day(), 8, 0),
                    worked,
                )
            })
            .collect();
        Self::over(
            Self::spec_settings(),
            entries,
            GroupBy::Project,
            Period::new(first, last).unwrap(),
        )
    }

    fn over(
        settings: Settings,
        entries: Vec<TimeEntry>,
        group_by: GroupBy,
        period: Period,
    ) -> Fixture {
        let projects = vec![Project {
            id: ProjectId(1),
            name: "Platform API".to_string(),
            color: "#4C8DFF".to_string(),
            billable_default: true,
            estimate_minutes: None,
            archived: false,
        }];
        let tags = vec![
            Tag {
                id: TagId(1),
                name: "backend".to_string(),
            },
            Tag {
                id: TagId(2),
                name: "ops".to_string(),
            },
        ];
        let report = ReportBuilder::build(&ReportInput {
            entries: &entries,
            projects: &projects,
            tags: &tags,
            settings: &settings,
            required: &RequiredHours::new(145, Default::default()),
            period,
            filter: ReportFilter::default(),
            group_by,
            zone: &FixedOffsetZone::new(0),
        });
        Fixture { report, settings }
    }

    /// Monthly 2600 USD, 145 h, 1x, deduct on.
    pub fn spec_settings() -> Settings {
        Settings {
            pay_mode: PayMode::Monthly,
            currency: Currency::Usd,
            amount: dec!(2600),
            required_hours_default: 145,
            overtime: Overtime::X1,
            deduct_missing: true,
            rounding: Rounding::Off,
            your_name: "Alex Doe".to_string(),
            manager_name: "Sam Lee".to_string(),
            ..Settings::default()
        }
    }

    pub fn entry(
        id: i64,
        project: Option<i64>,
        tags: &[i64],
        description: &str,
        start_utc_ms: i64,
        minutes: i64,
    ) -> TimeEntry {
        TimeEntry {
            id: EntryId(id),
            description: description.to_string(),
            project_id: project.map(ProjectId),
            billable: true,
            tag_ids: tags.iter().copied().map(TagId).collect(),
            start_utc_ms,
            end_utc_ms: Some(start_utc_ms + minutes * MILLIS_PER_MINUTE),
        }
    }

    pub fn input(&self, kind: ReportKind, options: ExportOptions) -> StatementInput<'_> {
        StatementInput {
            report: &self.report,
            settings: &self.settings,
            kind,
            options,
            filters: AppliedFilters {
                project: None,
                tag: None,
                billable: BillableFilter::Any,
            },
            required_note: "145h · default".to_string(),
            zone_label: "Asia/Tehran (UTC+03:30)".to_string(),
            zone_name: "Asia/Tehran".to_string(),
        }
    }

    /// The CSV of a report kind with the UI default options, as text.
    pub fn csv(fixture: &Fixture, kind: ReportKind) -> String {
        let document = DocumentBuilder::build(&fixture.input(kind, Self::defaults()));
        let bytes = CsvWriter::write(&document).unwrap();
        String::from_utf8(bytes[CSV_BOM.len()..].to_vec()).unwrap()
    }

    /// The XLSX package of a report kind.
    pub fn xlsx(fixture: &Fixture, kind: ReportKind, options: ExportOptions) -> Vec<u8> {
        XlsxWriter::write(&DocumentBuilder::build(&fixture.input(kind, options))).unwrap()
    }

    /// The JSON of a report kind, parsed.
    pub fn json(fixture: &Fixture, kind: ReportKind, options: ExportOptions) -> serde_json::Value {
        serde_json::from_slice(&JsonWriter::write(&fixture.input(kind, options)).unwrap()).unwrap()
    }

    /// The PDF pages of a report kind, laid out with the bundled fonts.
    pub fn layout(fixture: &Fixture, kind: ReportKind, options: ExportOptions) -> Vec<LaidPage> {
        let document = DocumentBuilder::build(&fixture.input(kind, options));
        PageLayout::lay_out(&document, &PdfFonts::load().unwrap())
    }

    pub fn all_options() -> ExportOptions {
        ExportOptions {
            salary: true,
            groups: true,
            entries: true,
            signature: true,
        }
    }

    /// The UI default: everything but the entries.
    pub fn defaults() -> ExportOptions {
        ExportOptions {
            entries: false,
            ..Self::all_options()
        }
    }
}
