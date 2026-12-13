#![allow(dead_code)]

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use std::sync::atomic::{AtomicUsize, Ordering};
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::{EntryId, ProjectId, TagId};
use tallyhour_core::types::project::Project;
use tallyhour_core::types::tag::Tag;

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
    _app: tauri::App<tauri::test::MockRuntime>,
}

impl Ipc {
    /// Registers every command and manages the state opened on `paths`' database file.
    pub fn open(paths: &tallyhour_lib::paths::AppPaths) -> Ipc {
        let app = tallyhour_lib::app::CommandRegistry::attach(tauri::test::mock_builder())
            .manage(tallyhour_lib::app::AppState::open(paths).unwrap())
            .build(tauri::test::mock_context(tauri::test::noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        Ipc { webview, _app: app }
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
