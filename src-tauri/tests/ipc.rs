mod support;

use serde_json::json;
use support::backup_fixture::BackupFixture;
use support::idle_desk::IdleDesk;
use support::import_fixture::ImportFixture;
use support::{tempdir, Ipc};
use tallyhour_core::period::PeriodPresets;
use tallyhour_core::types::{PresetKind, SettingsField, ZoneOption};
use tallyhour_core::zone::SystemZone;
use tallyhour_export::types::ExportOptionKey;
use tallyhour_lib::paths::AppPaths;
use tallyhour_lib::types::{
    CalendarWeekView, EntryView, ExportPreview, IdlePromptView, ImportDone, ImportPreview,
    MonthOverrideView, Now, PeriodView, PresetView, ProjectView, ProjectsPage, RecentEntries,
    ReportView, RestoreDone, SalaryPreview, SettingsForm, SettingsSaveResult, TagRowView, TagView,
    ZoneView,
};
use tallyhour_store::database::Database;

// The real command layer through Tauri's mock runtime, on a database file.
#[test]
fn timer_survives_reopening_through_commands() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let fields =
        json!({ "description": "Spec", "project_id": null, "tag_ids": [], "billable": true });
    {
        let ipc = Ipc::open(&paths);
        let started: EntryView = ipc.call("start_timer", json!({ "fields": fields }));
        assert_eq!(started.to, None);
    } // app dropped: like quitting
    let ipc = Ipc::open(&paths);
    let running: Option<EntryView> = ipc.call("get_running", json!({}));
    assert_eq!(running.unwrap().description, "Spec");
    let recent: RecentEntries = ipc.call("list_recent", json!({ "days": 14 }));
    assert!(recent.days.is_empty()); // a running entry is not a recent entry
    let stopped: Option<EntryView> = ipc.call("stop_timer", json!({}));
    let stopped = stopped.unwrap();
    assert_eq!(stopped.description, "Spec");
    assert!(stopped.minutes.is_some());
}

#[test]
fn project_and_tag_commands_round_trip() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let input = json!({ "name": "Ops", "color": "#2BB3A3", "billable_default": false, "estimate_hours": "40" });
    let made: ProjectView = ipc.call("add_project", json!({ "input": input }));
    let _: EntryView = ipc.call(
        "create_entry",
        json!({
            "fields": { "description": "x", "project_id": made.id, "tag_ids": [], "billable": false },
            "span": { "date": "2026-11-02", "from": "09:00", "to": "10:00" }
        }),
    );
    let refused = ipc.call_error("delete_project", json!({ "id": made.id }));
    assert_eq!(
        (refused.code.as_str(), refused.message.as_str()),
        (
            "project_has_entries",
            "It has time entries. Archive it instead."
        )
    );
    let archived: ProjectView = ipc.call(
        "set_project_archived",
        json!({ "id": made.id, "archived": true }),
    );
    assert!(archived.archived);
    let page: ProjectsPage = ipc.call("get_projects_page", json!({ "include_archived": true }));
    assert_eq!(page.rows[0].estimate_hours, Some(40));
    let tag: TagView = ipc.call("create_tag", json!({ "name": "team" }));
    let _: () = ipc.call("delete_tag", json!({ "id": tag.id }));
    let rows: Vec<TagRowView> = ipc.call("list_tag_rows", json!({}));
    assert!(rows.is_empty());
}

#[test]
fn settings_commands_and_database_path() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let mut form: SettingsForm = ipc.call("get_settings", json!({}));
    form.required_hours = "0".into();
    let result: SettingsSaveResult = ipc.call("save_settings", json!({ "form": form }));
    assert_eq!(result.error.unwrap().field, SettingsField::RequiredHours);
    let path: String = ipc.call("get_database_path", json!({}));
    assert!(path.ends_with("tallyhour.db"));
}

#[test]
fn time_zone_commands_round_trip() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let view: ZoneView = ipc.call("set_time_zone", json!({ "choice": "Asia/Tehran" }));
    assert_eq!(view.name, "Asia/Tehran");
    let read: ZoneView = ipc.call("get_time_zone", json!({}));
    assert_eq!(read.choice.as_deref(), Some("Asia/Tehran"));
    let options: Vec<ZoneOption> = ipc.call("list_time_zones", json!({}));
    assert!(options.len() > 1);
    assert!(options[0].label.starts_with("System ("));
}

#[test]
fn month_override_and_salary_preview_commands() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let set: Vec<MonthOverrideView> = ipc.call(
        "set_month_override",
        json!({ "year_month": "2026-11", "hours": "120" }),
    );
    let listed: Vec<MonthOverrideView> = ipc.call("list_month_overrides", json!({}));
    assert_eq!(listed, set);
    assert_eq!(
        (listed[0].year_month.as_str(), listed[0].hours),
        ("2026-11", 120)
    );
    let preview: SalaryPreview = ipc.call("salary_preview", json!({}));
    let last_month = PeriodPresets::resolve(PresetKind::LastMonth, Now::current(&SystemZone).today);
    assert_eq!(preview.period_label, last_month.label());
    let removed: Vec<MonthOverrideView> =
        ipc.call("remove_month_override", json!({ "year_month": "2026-11" }));
    assert!(removed.is_empty());
}

#[test]
fn report_commands_round_trip() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let _: EntryView = ipc.call("create_entry", json!({ "fields": { "description": "x", "project_id": null, "tag_ids": [], "billable": true }, "span": { "date": "2026-11-02", "from": "09:00", "to": "17:00" } }));
    let nov = json!({ "start": "2026-11-01", "end": "2026-11-30" });
    let filter = json!({ "project_id": null, "tag_id": null, "billable": "any" });
    let view: ReportView = ipc.call("get_report", json!({ "query": { "period": nov, "filter": filter, "group_by": "project", "detail_limit": 50 } }));
    assert_eq!(
        (
            view.kpis.worked.hours.as_str(),
            view.detail.rows[0].entry.description.as_str()
        ),
        ("8", "x")
    );
    let presets: Vec<PresetView> = ipc.call("report_presets", json!({}));
    assert_eq!((presets.len(), presets[5].kind), (9, PresetKind::LastMonth));
    let shifted: PeriodView = ipc.call("shift_period", json!({ "period": nov, "direction": -1 }));
    assert_eq!(
        (shifted.start.as_str(), shifted.end.as_str()),
        ("2026-10-01", "2026-10-31")
    );
    let refused = ipc.call_error("get_report", json!({ "query": { "period": { "start": "2026-11-30", "end": "2026-11-01" }, "filter": filter, "group_by": "project", "detail_limit": 50 } }));
    assert_eq!(
        (refused.code.as_str(), refused.message.as_str()),
        ("invalid_input", "Pick a valid period")
    );
    let preview: SalaryPreview = ipc.call("salary_preview", json!({ "period": nov }));
    assert_eq!(
        (preview.period_label.as_str(), preview.worked.as_str()),
        ("Nov 1 – Nov 30, 2026", "8:00")
    );
}

#[test]
fn export_preview_round_trips() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let _: EntryView = ipc.call(
        "create_entry",
        json!({ "fields": { "description": "x", "project_id": null, "tag_ids": [], "billable": true },
            "span": { "date": "2026-11-02", "from": "09:00", "to": "17:00" } }),
    );
    let request = json!({ "period": { "start": "2026-11-01", "end": "2026-11-30" },
        "filter": { "project_id": null, "tag_id": null, "billable": "any" },
        "group_by": "project", "format": "csv", "kind": "summary",
        "options": { "salary": true, "groups": true, "entries": false, "signature": true } });
    let preview: ExportPreview = ipc.call("export_preview", json!({ "request": request }));
    assert_eq!(
        preview.file_name,
        "tallyhour-summary-2026-11-01_2026-11-30.csv"
    );
    assert_eq!(preview.locked, Some(ExportOptionKey::Groups));
    assert!(preview
        .text
        .unwrap()
        .starts_with("Project,Entries,Hours,Decimal hours,Share\nNo project,1,8:00,8.00,100.0%"));
}

#[test]
fn calendar_week_command_round_trip() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let w: CalendarWeekView = ipc.call("calendar_week", json!({ "offset": -1 }));
    assert_eq!(
        (w.offset, w.days.len(), w.hours.len(), w.window_minutes),
        (-1, 7, 13, 780)
    );
    assert!(w.days[0].label.starts_with("Mon "));
}

#[test]
fn idle_commands_without_a_prompt() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
    assert!(pending.is_none());
    let refused = ipc.call_error("resolve_idle", json!({ "prompt_id": 1, "choice": "keep" }));
    assert_eq!(
        (refused.code.as_str(), refused.message.as_str()),
        ("invalid_input", IdleDesk::STALE)
    );
}

#[test]
fn idle_commands_answer_a_waiting_prompt_once() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let prompt = ipc.ask_idle();
    for _ in 0..2 {
        let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
        assert_eq!(pending, Some(prompt.clone()));
    }
    let answer = json!({ "prompt_id": prompt.prompt_id, "choice": "keep" });
    let kept: Option<EntryView> = ipc.call("resolve_idle", answer.clone());
    assert_eq!(kept.map(|entry| entry.id), Some(prompt.entry_id));
    let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
    assert!(pending.is_none());
    let refused = ipc.call_error("resolve_idle", answer);
    assert_eq!(
        (refused.code.as_str(), refused.message.as_str()),
        ("invalid_input", IdleDesk::STALE)
    );
}

#[test]
fn a_failed_idle_answer_leaves_the_prompt_pending() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let prompt = ipc.ask_idle();
    let answer = json!({ "prompt_id": prompt.prompt_id, "choice": "keep" });
    let other = Database::open(&paths.db_path()).unwrap();
    other
        .conn()
        .execute_batch("ALTER TABLE entries RENAME TO entries_away")
        .unwrap();
    let failed = ipc.call_error("resolve_idle", answer.clone());
    assert_eq!(failed.code, "database");
    let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
    assert_eq!(pending, Some(prompt.clone()));
    other
        .conn()
        .execute_batch("ALTER TABLE entries_away RENAME TO entries")
        .unwrap();
    let kept: Option<EntryView> = ipc.call("resolve_idle", answer);
    assert!(kept.is_some());
    let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
    assert!(pending.is_none());
}

#[test]
fn an_answer_to_another_prompt_is_refused_and_keeps_the_waiting_one() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    let ipc = Ipc::open(&paths);
    let prompt = ipc.ask_idle();
    let refused = ipc.call_error(
        "resolve_idle",
        json!({ "prompt_id": prompt.prompt_id + 1, "choice": "stop" }),
    );
    assert_eq!(refused.message, IdleDesk::STALE);
    let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
    assert_eq!(pending, Some(prompt));
    let running: Option<EntryView> = ipc.call("get_running", json!({}));
    assert!(running.is_some());
}

// The pick command opens a real dialog and is not called here; `ImportStaging`, which it runs
// once a path is picked, is tested in import_service.rs.
#[test]
fn import_commands_preview_commit_and_cancel() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    ipc.pending()
        .import
        .put(ImportFixture::staged(ImportFixture::AMBIGUOUS));
    let preview: ImportPreview = ipc.call(
        "import_clockify_preview",
        json!({ "date_order": "day_first" }),
    );
    assert!(preview.can_import);
    let done: ImportDone = ipc.call(
        "import_clockify_commit",
        json!({ "date_order": "day_first" }),
    );
    assert_eq!(done.entries, 2);
    assert_eq!(
        ipc.call_error("import_clockify_commit", json!({ "date_order": null }))
            .message,
        "Pick the file again"
    );
    ipc.pending()
        .import
        .put(ImportFixture::staged(ImportFixture::AMBIGUOUS));
    let () = ipc.call("import_clockify_cancel", json!({}));
    assert_eq!(
        ipc.call_error(
            "import_clockify_preview",
            json!({ "date_order": "day_first" })
        )
        .message,
        "Pick the file again"
    );
}

// The pick and save commands open real dialogs and are not called here; `RestoreStaging` and
// `BackupService`, which they run once a path is picked, are tested in backup_service.rs.
#[test]
fn restore_commands_confirm_and_cancel() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    ipc.ask_idle();
    ipc.pending().restore.put(BackupFixture::staged_empty());
    let done: RestoreDone = ipc.call("restore_confirm", json!({}));
    assert!(dir
        .path()
        .join("tallyhour")
        .join(&done.safety_copy)
        .exists());
    let running: Option<EntryView> = ipc.call("get_running", json!({}));
    assert_eq!(running, None);
    assert!(ipc.inbox().pending().is_none());
    assert_eq!(ipc.epoch().current(), 1);
    assert_eq!(
        ipc.call_error("restore_confirm", json!({})).message,
        "Pick the file again"
    );
    ipc.pending().restore.put(BackupFixture::staged_empty());
    let () = ipc.call("restore_cancel", json!({}));
    assert_eq!(
        ipc.call_error("restore_confirm", json!({})).message,
        "Pick the file again"
    );
    assert_eq!(ipc.epoch().current(), 1);
}
