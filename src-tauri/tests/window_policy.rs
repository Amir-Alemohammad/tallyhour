use tallyhour_lib::app::WindowPolicy;
use tallyhour_lib::types::TrayPresence;

#[test]
fn an_absent_presence_means_a_close_quits() {
    assert!(!WindowPolicy::hides_on_close(None));
}

#[test]
fn a_close_hides_only_when_the_tray_was_created() {
    assert!(WindowPolicy::hides_on_close(Some(TrayPresence(true))));
    assert!(!WindowPolicy::hides_on_close(Some(TrayPresence(false))));
}
