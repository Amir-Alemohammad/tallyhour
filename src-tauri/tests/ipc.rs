mod support;

use serde_json::json;
use support::{tempdir, Ipc};
use tallyhour_core::period::PeriodPresets;
use tallyhour_core::types::{PresetKind, SettingsField};
use tallyhour_lib::paths::AppPaths;
use tallyhour_lib::types::Now;
use tallyhour_lib::types::{
    EntryView, MonthOverrideView, ProjectView, ProjectsPage, RecentEntries, SalaryPreview,
    SettingsForm, SettingsSaveResult, TagRowView, TagView,
};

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
    let last_month = PeriodPresets::resolve(PresetKind::LastMonth, Now::system().today);
    assert_eq!(preview.period_label, last_month.label());
    let removed: Vec<MonthOverrideView> =
        ipc.call("remove_month_override", json!({ "year_month": "2026-11" }));
    assert!(removed.is_empty());
}
