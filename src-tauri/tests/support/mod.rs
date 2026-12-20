#![allow(dead_code)]

use std::path::{Path, PathBuf};

use chrono::{Datelike, NaiveDate, NaiveDateTime};
use std::sync::atomic::{AtomicUsize, Ordering};
use tallyhour_core::types::entry::{EntryDraft, TimeEntry};
use tallyhour_core::types::ids::{EntryId, ProjectId, TagId};
use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::GroupBy;
use tallyhour_core::types::tag::Tag;
use tallyhour_core::types::{Period, Settings};
use tallyhour_core::zone::{FixedOffsetZone, LocalZone};
use tallyhour_export::types::{ExportFormat, ExportOptions, ReportKind};
use tallyhour_lib::app::LiveZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{EntryService, ExportService, ReportService, TimerService};
use tallyhour_lib::types::{
    BillableChoice, BlockSpan, ColumnSlot, ExportRequest, ExportSaved, Now, ReportFilterInput,
    ReportQuery,
};
use tallyhour_lib::types::{CalendarWeekView, PreviewTable};
use tallyhour_lib::views::{CalendarWeekMapper, CalendarWindow, CatalogLookup, EntryViewMapper};
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::settings::SettingsRepo;
use tallyhour_store::repos::tags::TagRepo;

pub mod backup_fixture;
pub mod fakes;
pub mod figure_fixture;
pub mod idle_desk;
pub mod idle_fixture;
pub mod import_fixture;
pub mod reminder_fixture;
pub mod runner_rig;
pub mod tray_fixture;
pub mod zone_fixture;

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

/// A unique scratch folder under the system temp dir, removed when dropped.
pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

pub fn tempdir() -> TempDir {
    let n = NEXT_DIR.fetch_add(1, Ordering::SeqCst);
    let path = std::env::temp_dir().join(format!("tallyhour-app-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&path).unwrap();
    TempDir { path }
}

pub fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// UTC epoch milliseconds for a calendar time.
pub fn utc(y: i32, m: u32, day: u32, h: u32, min: u32) -> i64 {
    d(y, m, day)
        .and_hms_opt(h, min, 0)
        .unwrap()
        .and_utc()
        .timestamp_millis()
}

pub fn projects() -> Vec<Project> {
    vec![Project {
        id: ProjectId(1),
        name: "Platform API".to_string(),
        color: "#4C8DFF".to_string(),
        billable_default: true,
        estimate_minutes: None,
        archived: false,
    }]
}

pub fn tags() -> Vec<Tag> {
    [(1, "team"), (2, "backend")]
        .into_iter()
        .map(|(id, name)| Tag {
            id: TagId(id),
            name: name.to_string(),
        })
        .collect()
}

/// An entry with a fixed description; `end_ms: None` makes it the running one.
pub fn entry(
    id: i64,
    start_ms: i64,
    end_ms: Option<i64>,
    project: Option<i64>,
    tags: &[i64],
) -> TimeEntry {
    TimeEntry {
        id: EntryId(id),
        description: format!("entry {id}"),
        project_id: project.map(ProjectId),
        billable: true,
        tag_ids: tags.iter().copied().map(TagId).collect(),
        start_utc_ms: start_ms,
        end_utc_ms: end_ms,
    }
}

/// An in-memory database with every migration applied.
pub fn migrated() -> tallyhour_store::database::Database {
    let mut db = tallyhour_store::database::Database::open_in_memory().unwrap();
    db.migrate().unwrap();
    db
}

/// Billable fields with no project and no tags.
pub fn fields(description: &str) -> tallyhour_lib::types::EntryFields {
    tallyhour_lib::types::EntryFields {
        description: description.to_string(),
        project_id: None,
        tag_ids: Vec::new(),
        billable: true,
    }
}

pub fn span(date: &str, from: &str, to: &str) -> tallyhour_lib::types::SpanInput {
    tallyhour_lib::types::SpanInput {
        date: date.to_string(),
        from: from.to_string(),
        to: to.to_string(),
    }
}

/// The app's real command layer on Tauri's mock runtime, with one webview to call from.
pub struct Ipc {
    webview: tauri::WebviewWindow<tauri::test::MockRuntime>,
    app: tauri::App<tauri::test::MockRuntime>,
}

impl Ipc {
    /// Registers every command and manages the state opened on `paths`' database file.
    pub fn open(paths: &tallyhour_lib::paths::AppPaths) -> Ipc {
        let app = tallyhour_lib::app::CommandRegistry::attach(tauri::test::mock_builder())
            .manage(tallyhour_lib::app::AppState::open(paths).unwrap())
            .manage(std::sync::Arc::new(
                tallyhour_lib::services::IdleInbox::default(),
            ))
            .manage(tallyhour_lib::app::PendingFiles::default())
            .manage(tallyhour_lib::app::LiveZone::new(
                tallyhour_core::zone::AppZone::from_setting(None),
            ))
            .manage(std::sync::Arc::new(
                tallyhour_lib::services::DataEpoch::default(),
            ))
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        Ipc { webview, app }
    }

    /// The files waiting for confirmation, as the pick commands would stage them.
    pub fn pending(&self) -> tauri::State<'_, tallyhour_lib::app::PendingFiles> {
        use tauri::Manager;
        self.app.state::<tallyhour_lib::app::PendingFiles>()
    }

    /// The idle inbox the app manages, as the tracking loop would fill it.
    pub fn inbox(&self) -> std::sync::Arc<tallyhour_lib::services::IdleInbox> {
        use tauri::Manager;
        self.app
            .state::<std::sync::Arc<tallyhour_lib::services::IdleInbox>>()
            .inner()
            .clone()
    }

    /// The data epoch the app manages, as the tracking runner reads it.
    pub fn epoch(&self) -> std::sync::Arc<tallyhour_lib::services::DataEpoch> {
        use tauri::Manager;
        self.app
            .state::<std::sync::Arc<tallyhour_lib::services::DataEpoch>>()
            .inner()
            .clone()
    }

    /// Starts "Spec" through the commands and puts a prompt about it into the inbox, as the
    /// tracking loop would; gives the prompt as the UI receives it.
    pub fn ask_idle(&self) -> tallyhour_lib::types::IdlePromptView {
        let fields = serde_json::json!({ "description": "Spec", "project_id": null, "tag_ids": [], "billable": true });
        let started: tallyhour_lib::types::EntryView =
            self.call("start_timer", serde_json::json!({ "fields": fields }));
        let period = tallyhour_lib::types::IdlePeriod {
            entry: tallyhour_lib::types::EntryKey::of_view(&started),
            since_ms: started.start_utc_ms,
            back_ms: started.start_utc_ms + 1,
        };
        let zone = FixedOffsetZone::new(0);
        self.inbox()
            .put(period, |prompt_id| {
                tallyhour_lib::views::IdlePromptMapper::view(prompt_id, &period, &started, &zone)
            })
            .unwrap()
    }

    /// Invokes `cmd` with `body` as its arguments; panics on an error response.
    pub fn call<T: serde::de::DeserializeOwned>(&self, cmd: &str, body: serde_json::Value) -> T {
        match self.invoke(cmd, body) {
            Ok(response) => response.deserialize().unwrap(),
            Err(error) => panic!("{cmd} failed: {error}"),
        }
    }

    /// Invokes `cmd` expecting a refusal; panics on success.
    pub fn call_error(
        &self,
        cmd: &str,
        body: serde_json::Value,
    ) -> tallyhour_lib::types::AppErrorPayload {
        match self.invoke(cmd, body) {
            Ok(_) => panic!("{cmd} unexpectedly succeeded"),
            Err(error) => serde_json::from_value(error).unwrap(),
        }
    }

    fn invoke(
        &self,
        cmd: &str,
        body: serde_json::Value,
    ) -> Result<tauri::ipc::InvokeResponseBody, serde_json::Value> {
        let request = tauri::webview::InvokeRequest {
            cmd: cmd.to_string(),
            callback: tauri::ipc::CallbackFn(0),
            error: tauri::ipc::CallbackFn(1),
            url: "tauri://localhost".parse().unwrap(),
            body: tauri::ipc::InvokeBody::Json(body),
            headers: Default::default(),
            invoke_key: tauri::test::INVOKE_KEY.to_string(),
        };
        tauri::test::get_ipc_response(&self.webview, request)
    }
}

/// A billable project dialog input.
pub fn input(name: &str, color: &str, estimate: &str) -> tallyhour_lib::types::ProjectInput {
    tallyhour_lib::types::ProjectInput {
        name: name.to_string(),
        color: color.to_string(),
        billable_default: true,
        estimate_hours: estimate.to_string(),
    }
}

pub fn period_input(start: &str, end: &str) -> tallyhour_lib::types::PeriodInput {
    tallyhour_lib::types::PeriodInput {
        start: start.to_string(),
        end: end.to_string(),
    }
}

pub fn ym(year: i32, month: u32) -> tallyhour_core::types::YearMonth {
    tallyhour_core::types::YearMonth { year, month }
}

pub fn november() -> tallyhour_core::types::Period {
    tallyhour_core::types::Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap()
}

/// Monthly 2600, overtime at 1x, deduction on.
pub fn monthly() -> tallyhour_core::types::Settings {
    tallyhour_core::types::Settings {
        amount: rust_decimal_macros::dec!(2600),
        ..Default::default()
    }
}

/// A report over `period` holding one unassigned entry of `minutes`: on Nov 2 at 08:00 UTC when
/// the period contains it, else on the period's first day.
pub fn november_report(
    settings: &tallyhour_core::types::Settings,
    required: &tallyhour_core::required::RequiredHours,
    period: tallyhour_core::types::Period,
    minutes: i64,
) -> tallyhour_core::types::report::Report {
    use tallyhour_core::types::report::{GroupBy, ReportFilter, ReportInput};
    let day = if period.contains(d(2026, 11, 2)) {
        d(2026, 11, 2)
    } else {
        period.start
    };
    let start = utc(day.year(), day.month(), day.day(), 8, 0);
    let entries = [entry(1, start, Some(start + minutes * 60_000), None, &[])];
    let zone = tallyhour_core::zone::FixedOffsetZone::new(0);
    tallyhour_core::report::builder::ReportBuilder::try_build(&ReportInput {
        entries: &entries,
        projects: &[],
        tags: &[],
        settings,
        required,
        period,
        filter: ReportFilter::default(),
        group_by: GroupBy::Project,
        zone: &zone,
    })
    .unwrap()
}

/// The KPI tiles of one entry of `minutes` in `period`, with 145 default required hours.
pub fn kpis(
    settings: &tallyhour_core::types::Settings,
    period: tallyhour_core::types::Period,
    minutes: i64,
) -> tallyhour_lib::types::ReportKpis {
    let required = tallyhour_core::required::RequiredHours::new(145, Default::default());
    let report = november_report(settings, &required, period, minutes);
    let note = tallyhour_lib::views::RequiredNoteMapper::note(&period, &required);
    tallyhour_lib::views::KpiMapper::kpis(&report, settings, note)
}

/// A chart bucket; `met` is true when `minutes` reaches `target`.
pub fn bucket(
    label: &str,
    minutes: i64,
    target: rust_decimal::Decimal,
    weekend: bool,
) -> tallyhour_core::types::report::ChartBucket {
    tallyhour_core::types::report::ChartBucket {
        label: label.to_string(),
        minutes,
        target_minutes: target,
        weekend,
        met: rust_decimal::Decimal::from(minutes) >= target,
    }
}

/// A report group line.
pub fn group(
    key: &str,
    name: &str,
    color: Option<&str>,
    subtitle: Option<&str>,
    minutes: i64,
    entry_count: u32,
    share: rust_decimal::Decimal,
) -> tallyhour_core::types::report::Group {
    tallyhour_core::types::report::Group {
        key: key.to_string(),
        name: name.to_string(),
        color: color.map(str::to_string),
        subtitle: subtitle.map(str::to_string),
        minutes,
        entry_count,
        share,
    }
}

/// A weekly column with `label`; the dates are placeholders.
pub fn column(label: &str) -> tallyhour_core::types::report::WeekColumn {
    tallyhour_core::types::report::WeekColumn {
        start: d(2026, 11, 2),
        end: d(2026, 11, 8),
        label: label.to_string(),
    }
}

/// A report request over `start`..`end` (`YYYY-MM-DD`): no filter, grouped by project, 50 detail rows.
pub fn query(start: &str, end: &str) -> ReportQuery {
    ReportQuery {
        period: period_input(start, end),
        filter: ReportFilterInput {
            project_id: None,
            tag_id: None,
            billable: BillableChoice::Any,
        },
        group_by: GroupBy::Project,
        detail_limit: 50,
    }
}

pub fn filter_input(
    project_id: Option<i64>,
    tag_id: Option<i64>,
    billable: BillableChoice,
) -> ReportFilterInput {
    ReportFilterInput {
        project_id,
        tag_id,
        billable,
    }
}

pub fn only_project(id: i64) -> ReportFilterInput {
    ReportFilterInput {
        project_id: Some(id),
        tag_id: None,
        billable: BillableChoice::Any,
    }
}

/// A migrated database with saved settings, read in UTC+3:30 (named `Asia/Tehran` in exports).
pub struct ReportStore {
    pub db: Database,
    pub zone: FixedOffsetZone,
    /// The same zone as `zone`, named, for the services that state it.
    pub live: LiveZone,
}

impl ReportStore {
    pub fn new(settings: &Settings) -> ReportStore {
        let db = migrated();
        SettingsRepo::new(&db).save(settings).unwrap();
        ReportStore {
            db,
            zone: FixedOffsetZone::new(210),
            live: zone_fixture::ZoneFixture::tehran_live(),
        }
    }

    pub fn service(&self) -> ReportService<'_> {
        ReportService::new(&self.db, &self.zone)
    }

    /// The report service reading in `zone` instead of the store's fixed one.
    pub fn service_in<'a>(&'a self, zone: &'a dyn LocalZone) -> ReportService<'a> {
        ReportService::new(&self.db, zone)
    }

    /// The week table of the Weekly PDF preview for November 2026 up to `end`.
    pub fn weekly_preview_table(&self, end: &str) -> PreviewTable {
        let request = export_request("2026-11-01", end, ExportFormat::Pdf, ReportKind::Weekly);
        let page = self.exports().preview(&request).unwrap().page.unwrap();
        page.tables
            .into_iter()
            .find(|table| {
                table
                    .columns
                    .first()
                    .is_some_and(|column| column.header == "Week")
            })
            .unwrap()
    }

    pub fn exports(&self) -> ExportService<'_> {
        ExportService::new(&self.db, &self.live)
    }

    /// Saves the export to the picked path the way the command does, loading only when picked.
    pub fn save_picked(
        &self,
        request: &ExportRequest,
        picked: Option<PathBuf>,
    ) -> Result<Option<ExportSaved>, AppError> {
        ExportService::save_if_picked(request, picked, || self.exports().load(request))
    }

    pub fn project(&self, name: &str) -> i64 {
        ProjectRepo::new(&self.db)
            .create(name, "#4C8DFF", true, None)
            .unwrap()
            .id
            .0
    }

    pub fn archive(&self, project: i64) {
        ProjectRepo::new(&self.db)
            .set_archived(ProjectId(project), true)
            .unwrap();
    }

    pub fn tag(&self, name: &str) -> i64 {
        TagRepo::new(&self.db).create(name).unwrap().id.0
    }

    /// Stores a billable finished entry of `minutes` starting at `start_ms`.
    pub fn entry(
        &self,
        description: &str,
        project: Option<i64>,
        tag_ids: &[i64],
        start_ms: i64,
        minutes: i64,
    ) {
        EntryRepo::new(&self.db)
            .create(&EntryDraft {
                description: description.to_string(),
                project_id: project.map(ProjectId),
                billable: true,
                tag_ids: tag_ids.iter().copied().map(TagId).collect(),
                start_utc_ms: start_ms,
                end_utc_ms: Some(start_ms + minutes * 60_000),
            })
            .unwrap();
    }
}

/// `settings` with an employee and a manager name.
pub fn named(settings: Settings) -> Settings {
    Settings {
        your_name: "Alex Doe".to_string(),
        manager_name: "Sam Lee".to_string(),
        ..settings
    }
}

/// An export request over `start`..`end`: no filter, grouped by project; the salary, groups and
/// signature options on, entries off.
pub fn export_request(
    start: &str,
    end: &str,
    format: ExportFormat,
    kind: ReportKind,
) -> ExportRequest {
    ExportRequest {
        period: period_input(start, end),
        filter: filter_input(None, None, BillableChoice::Any),
        group_by: GroupBy::Project,
        format,
        kind,
        options: ExportOptions {
            salary: true,
            groups: true,
            entries: false,
            signature: true,
        },
    }
}

/// Fixtures for the calendar layout tests.
pub struct CalendarSupport;

impl CalendarSupport {
    /// A local wall-clock time on `date`.
    pub fn at(date: NaiveDate, h: u32, m: u32) -> NaiveDateTime {
        date.and_hms_opt(h, m, 0).unwrap()
    }

    /// The span of an entry on December 8, 2026 from `start` to `end`, each
    /// `(day-of-December, hour, minute)`.
    pub fn span(start: (u32, u32, u32), end: (u32, u32, u32)) -> BlockSpan {
        CalendarWindow::span(
            d(2026, 12, 8),
            Self::at(d(2026, 12, start.0), start.1, start.2),
            Self::at(d(2026, 12, end.0), end.1, end.2),
        )
    }

    pub fn block_span(
        top: i64,
        height: i64,
        visible: i64,
        cut_top: bool,
        cut_bottom: bool,
    ) -> BlockSpan {
        BlockSpan {
            top,
            height,
            visible,
            cut_top,
            cut_bottom,
        }
    }

    pub fn cs(column: u32, columns: u32) -> ColumnSlot {
        ColumnSlot { column, columns }
    }

    /// The test clock: Wednesday December 9, 2026 at 10:12 local (UTC+3:30).
    pub fn now() -> i64 {
        utc(2026, 12, 9, 6, 42)
    }

    /// The test clock as the services read it.
    pub fn clock() -> Now {
        Now {
            utc_ms: Self::now(),
            today: d(2026, 12, 9),
        }
    }

    /// A migrated database holding "Spec" (Tue Dec 8 09:00-10:30), "Old" (Tue Dec 1 09:00-10:00)
    /// and a running "Live" started at 09:12 on the test day, all in UTC+3:30.
    pub fn seeded() -> Database {
        let db = migrated();
        let zone = FixedOffsetZone::new(210);
        let entries = EntryService::new(&db, &zone);
        entries
            .create(&fields("Spec"), &span("2026-12-08", "09:00", "10:30"))
            .unwrap();
        entries
            .create(&fields("Old"), &span("2026-12-01", "09:00", "10:00"))
            .unwrap();
        TimerService::new(&db, &zone)
            .start(&fields("Live"), utc(2026, 12, 9, 5, 42))
            .unwrap();
        db
    }

    /// The week of Monday December 7, 2026 in UTC+3:30, today being Wednesday.
    pub fn week(entries: &[TimeEntry]) -> CalendarWeekView {
        Self::week_in(&FixedOffsetZone::new(210), d(2026, 12, 7), entries)
    }

    /// The week starting `monday` in `zone`, mapped at the test clock.
    pub fn week_in(
        zone: &dyn LocalZone,
        monday: NaiveDate,
        entries: &[TimeEntry],
    ) -> CalendarWeekView {
        let lookup = CatalogLookup::new(projects(), tags());
        let mapper = EntryViewMapper::new(&lookup, zone);
        let period = Period::new(monday, monday + chrono::Days::new(6)).unwrap();
        CalendarWeekMapper::new(&mapper, zone, d(2026, 12, 9), Self::now()).map(0, &period, entries)
    }
}

/// A zone whose offset changes once, at `switch_utc_ms`.
pub struct DstZone {
    switch_utc_ms: i64,
    before_minutes: i32,
    after_minutes: i32,
}

impl DstZone {
    pub fn new(switch_utc_ms: i64, before_minutes: i32, after_minutes: i32) -> DstZone {
        DstZone {
            switch_utc_ms,
            before_minutes,
            after_minutes,
        }
    }

    fn shifted(utc_ms: i64, minutes: i32) -> NaiveDateTime {
        chrono::DateTime::from_timestamp_millis(utc_ms + i64::from(minutes) * 60_000)
            .unwrap()
            .naive_utc()
    }

    fn instant(local: NaiveDateTime, minutes: i32) -> i64 {
        local.and_utc().timestamp_millis() - i64::from(minutes) * 60_000
    }
}

impl LocalZone for DstZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        let minutes = if utc_ms < self.switch_utc_ms {
            self.before_minutes
        } else {
            self.after_minutes
        };
        Self::shifted(utc_ms, minutes)
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        let before = Self::instant(local, self.before_minutes);
        if before < self.switch_utc_ms {
            return Some(before);
        }
        let after = Self::instant(local, self.after_minutes);
        (after >= self.switch_utc_ms).then_some(after)
    }
}

/// Staged imports for the staging tests.
pub struct PickedFixture;

impl PickedFixture {
    /// An empty file called `name`, staged as the import pick stages it.
    pub fn staged(name: &str) -> tallyhour_lib::types::StagedImport {
        tallyhour_lib::types::StagedImport {
            file_name: name.into(),
            table: tallyhour_core::types::clockify::ClockifyTable { records: vec![] },
            detection: tallyhour_core::types::clockify::DateDetection::Ambiguous,
        }
    }
}
