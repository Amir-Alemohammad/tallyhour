use tallyhour_lib::platform::TrayMenuShape;
use tallyhour_lib::types::TrayMenu;
use tauri::menu::{Menu, MenuItemKind};
use tauri::test::{mock_app, MockRuntime};

const SEPARATOR: &str = "-";

/// The menu's items as `id: text` (separators as `-`), in order.
struct Layout;

impl Layout {
    fn of(menu: &Menu<MockRuntime>) -> Vec<String> {
        menu.items()
            .unwrap()
            .iter()
            .map(|item| match item {
                MenuItemKind::MenuItem(item) => {
                    format!("{}: {}", item.id().as_ref(), item.text().unwrap())
                }
                _ => SEPARATOR.to_string(),
            })
            .collect()
    }

    fn idle() -> Vec<&'static str> {
        vec![
            "tray-start: ▶  Start timer",
            SEPARATOR,
            "tray-open: Open Tallyhour",
            "tray-quit: Quit",
        ]
    }

    fn tracking_menu(description: &str, detail: &str) -> TrayMenu {
        TrayMenu::Tracking {
            description: description.to_string(),
            detail: detail.to_string(),
        }
    }

    fn tracking(description: &str, detail: &str) -> Vec<String> {
        vec![
            format!("tray-description: {description}"),
            format!("tray-detail: {detail}"),
            SEPARATOR.to_string(),
            "tray-stop: ■  Stop timer".to_string(),
            SEPARATOR.to_string(),
            "tray-open: Open Tallyhour".to_string(),
            "tray-quit: Quit".to_string(),
        ]
    }
}

#[test]
fn a_new_menu_is_the_idle_menu() {
    let app = mock_app();
    let shape = TrayMenuShape::new(app.handle()).unwrap();
    assert_eq!(Layout::of(shape.menu()), Layout::idle());
}

#[test]
fn showing_the_tracking_menu_adds_the_header_and_stop() {
    let app = mock_app();
    let shape = TrayMenuShape::new(app.handle()).unwrap();
    shape
        .show(&Layout::tracking_menu("Design", "since 09:00"))
        .unwrap();
    assert_eq!(
        Layout::of(shape.menu()),
        Layout::tracking("Design", "since 09:00")
    );
}

#[test]
fn switching_back_and_forth_keeps_the_same_menu() {
    let app = mock_app();
    let shape = TrayMenuShape::new(app.handle()).unwrap();
    let id = shape.menu().id().clone();
    shape
        .show(&Layout::tracking_menu("Design", "since 09:00"))
        .unwrap();
    shape.show(&TrayMenu::Idle).unwrap();
    assert_eq!(Layout::of(shape.menu()), Layout::idle());
    shape
        .show(&Layout::tracking_menu("Docs", "since 10:00"))
        .unwrap();
    assert_eq!(shape.menu().id(), &id);
    assert_eq!(
        Layout::of(shape.menu()),
        Layout::tracking("Docs", "since 10:00")
    );
}

#[test]
fn showing_the_same_shape_again_changes_nothing() {
    let app = mock_app();
    let shape = TrayMenuShape::new(app.handle()).unwrap();
    shape.show(&TrayMenu::Idle).unwrap();
    assert_eq!(Layout::of(shape.menu()), Layout::idle());
}

#[test]
fn the_header_lines_change_in_place() {
    let app = mock_app();
    let shape = TrayMenuShape::new(app.handle()).unwrap();
    shape
        .show(&Layout::tracking_menu("Design", "since 09:00"))
        .unwrap();
    shape.set_header("Design", "1h 00m").unwrap();
    assert_eq!(
        Layout::of(shape.menu()),
        Layout::tracking("Design", "1h 00m")
    );
}

#[test]
fn a_header_change_while_idle_is_ignored() {
    let app = mock_app();
    let shape = TrayMenuShape::new(app.handle()).unwrap();
    shape.set_header("Design", "1h 00m").unwrap();
    assert_eq!(Layout::of(shape.menu()), Layout::idle());
}
