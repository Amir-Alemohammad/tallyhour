use tallyhour_lib::platform::{OutageLog, SystemIdle};
use tallyhour_lib::types::IdleReading;

/// Reads the real session bus: run it by hand on a GNOME desktop with `--ignored`.
#[test]
#[ignore = "needs a GNOME session bus"]
fn mutter_reports_an_idle_time() {
    assert!(matches!(SystemIdle::source().idle_ms(), IdleReading::Ms(_)));
}

#[test]
fn an_outage_is_logged_once_and_again_after_a_recovery() {
    let mut log = OutageLog::default();
    assert!(log.take_first_failure());
    assert!(!log.take_first_failure());
    log.recovered();
    assert!(log.take_first_failure());
}
