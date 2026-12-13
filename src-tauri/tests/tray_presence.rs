use tallyhour_lib::types::TrayPresence;

#[test]
fn a_close_hides_the_window_only_when_a_tray_exists() {
    assert!(TrayPresence(true).hides_on_close());
    assert!(!TrayPresence(false).hides_on_close());
}
