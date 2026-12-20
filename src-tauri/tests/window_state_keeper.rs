use tallyhour_lib::app::WindowStateKeeper;
use tallyhour_lib::constants::WINDOW_STATE_FLAGS;
use tauri::{PhysicalPosition, PhysicalSize, WindowEvent};
use tauri_plugin_window_state::StateFlags;

#[test]
fn the_size_is_saved_when_the_window_loses_focus() {
    assert!(WindowStateKeeper::saves_on(&WindowEvent::Focused(false)));
}

#[test]
fn focus_gained_moves_and_resizes_do_not_write_the_file() {
    assert!(!WindowStateKeeper::saves_on(&WindowEvent::Focused(true)));
    assert!(!WindowStateKeeper::saves_on(&WindowEvent::Resized(
        PhysicalSize::new(800, 600)
    )));
    assert!(!WindowStateKeeper::saves_on(&WindowEvent::Moved(
        PhysicalPosition::new(10, 10)
    )));
}

#[test]
fn size_and_position_are_kept_but_not_whether_the_window_was_hidden() {
    assert!(WINDOW_STATE_FLAGS.contains(StateFlags::SIZE | StateFlags::POSITION));
    assert!(WINDOW_STATE_FLAGS.contains(StateFlags::MAXIMIZED));
    assert!(!WINDOW_STATE_FLAGS.contains(StateFlags::VISIBLE));
}
