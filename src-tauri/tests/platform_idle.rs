mod support;

use tallyhour_lib::platform::OutageLog;
use tallyhour_lib::platform::SystemIdle;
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
    assert!(log.first_failure());
    assert!(!log.first_failure());
    log.recovered();
    assert!(log.first_failure());
}

#[cfg(target_os = "linux")]
mod mutter_errors {
    use crate::support::zbus_fixture::ZbusFixture;
    use tallyhour_lib::constants::MUTTER_MISSING_ERRORS;
    use tallyhour_lib::platform::MutterIdle;
    use tallyhour_lib::types::IdleReading;

    #[test]
    fn a_missing_service_is_no_source() {
        for name in MUTTER_MISSING_ERRORS {
            assert_eq!(
                MutterIdle::reading_for(&ZbusFixture::method_error(name)),
                IdleReading::NoSource
            );
        }
    }

    #[test]
    fn any_other_error_is_a_passing_failure() {
        let other = ZbusFixture::method_error("org.freedesktop.DBus.Error.NoReply");
        assert_eq!(MutterIdle::reading_for(&other), IdleReading::Failed);
        let timeout =
            zbus::Error::InputOutput(std::io::Error::from(std::io::ErrorKind::TimedOut).into());
        assert_eq!(MutterIdle::reading_for(&timeout), IdleReading::Failed);
    }
}
