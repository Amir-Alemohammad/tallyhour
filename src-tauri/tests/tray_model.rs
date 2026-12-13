mod support;

use support::tray_fixture::TrayFixture as F;
use tallyhour_lib::types::{TrayChange, TrayMenu, TrayModel};
use tallyhour_lib::views::{TrayDiff, TrayModelMapper};

#[test]
fn tracking_shows_title_tooltip_and_header() {
    let model = TrayModelMapper::model(Some(&F::spec()), F::NOW, true);
    assert_eq!(model.title.as_deref(), Some("● 1:24:05"));
    assert_eq!(model.tooltip, "Tallyhour · 1:24:05");
    assert_eq!(
        model.menu,
        TrayMenu::Tracking {
            description: "Export spec for salary report".into(),
            detail: "● Platform API · 1:24:05".into(),
        }
    );
}

#[test]
fn top_bar_switch_off_hides_only_the_title() {
    let model = TrayModelMapper::model(Some(&F::spec()), F::NOW, false);
    assert_eq!(model.title, None);
    assert_eq!(model.tooltip, "Tallyhour · 1:24:05");
}

#[test]
fn blank_description_idle_state_and_clock_skew() {
    let blank = F::running_view(7, "", "No project", F::START);
    assert!(matches!(
        TrayModelMapper::model(Some(&blank), F::NOW, true).menu,
        TrayMenu::Tracking { ref description, .. } if description == "(no description)"
    ));
    assert_eq!(
        TrayModelMapper::model(None, F::NOW, true),
        TrayModel {
            title: None,
            tooltip: "Tallyhour".into(),
            menu: TrayMenu::Idle
        }
    );
    assert_eq!(
        TrayModelMapper::model(Some(&F::spec()), F::START - 1_000, true)
            .title
            .as_deref(),
        Some("● 0:00:00")
    );
}

#[test]
fn diff_rebuilds_the_menu_only_when_its_shape_changes() {
    let first = TrayModelMapper::model(Some(&F::spec()), F::NOW, true);
    let next = TrayModelMapper::model(Some(&F::spec()), F::NOW + 1_000, true);
    let idle = TrayModelMapper::model(None, F::NOW, true);
    assert_eq!(
        TrayDiff::changes(None, &first),
        vec![
            TrayChange::Menu(first.menu.clone()),
            TrayChange::Title(first.title.clone()),
            TrayChange::Tooltip(first.tooltip.clone())
        ]
    );
    assert_eq!(
        TrayDiff::changes(Some(&first), &next),
        vec![
            TrayChange::Header {
                description: "Export spec for salary report".into(),
                detail: "● Platform API · 1:24:06".into()
            },
            TrayChange::Title(Some("● 1:24:06".into())),
            TrayChange::Tooltip("Tallyhour · 1:24:06".into())
        ]
    );
    assert_eq!(TrayDiff::changes(Some(&next), &next), vec![]);
    assert_eq!(
        TrayDiff::changes(Some(&next), &idle),
        vec![
            TrayChange::Menu(TrayMenu::Idle),
            TrayChange::Title(None),
            TrayChange::Tooltip("Tallyhour".into())
        ]
    );
    assert_eq!(TrayDiff::changes(Some(&idle), &idle), vec![]);
}
