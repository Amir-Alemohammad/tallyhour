mod support;

use serde_json::json;
use support::{tempdir, Ipc};
use tallyhour_lib::paths::AppPaths;
use tallyhour_lib::types::{EntryView, RecentEntries};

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
