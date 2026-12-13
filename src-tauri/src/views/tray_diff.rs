use crate::types::{TrayChange, TrayMenu, TrayModel};

/// Works out what the tray must update between two models.
pub struct TrayDiff;

impl TrayDiff {
    pub fn changes(previous: Option<&TrayModel>, next: &TrayModel) -> Vec<TrayChange> {
        let mut changes = Vec::new();
        changes.extend(Self::menu_change(previous, next));
        if previous.map(|model| &model.title) != Some(&next.title) {
            changes.push(TrayChange::Title(next.title.clone()));
        }
        if previous.map(|model| &model.tooltip) != Some(&next.tooltip) {
            changes.push(TrayChange::Tooltip(next.tooltip.clone()));
        }
        changes
    }

    fn menu_change(previous: Option<&TrayModel>, next: &TrayModel) -> Option<TrayChange> {
        let Some(previous) = previous else {
            return Some(TrayChange::Menu(next.menu.clone()));
        };
        match (&previous.menu, &next.menu) {
            (TrayMenu::Idle, TrayMenu::Idle) => None,
            (
                TrayMenu::Tracking {
                    description,
                    detail,
                },
                TrayMenu::Tracking {
                    description: next_description,
                    detail: next_detail,
                },
            ) => (description != next_description || detail != next_detail).then(|| {
                TrayChange::Header {
                    description: next_description.clone(),
                    detail: next_detail.clone(),
                }
            }),
            _ => Some(TrayChange::Menu(next.menu.clone())),
        }
    }
}
