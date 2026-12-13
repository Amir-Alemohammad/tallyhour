use tallyhour_lib::platform::SystemIdle;
use tallyhour_lib::types::IdleReading;

/// Reads the real session bus: run it by hand on a GNOME desktop with `--ignored`.
#[test]
#[ignore = "needs a GNOME session bus"]
fn mutter_reports_an_idle_time() {
    assert!(matches!(SystemIdle::source().idle_ms(), IdleReading::Ms(_)));
}
