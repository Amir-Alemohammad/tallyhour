use std::sync::Mutex;

use tauri::menu::{IsMenuItem, Menu};
use tauri::{AppHandle, Runtime};

use super::{MenuLabel, TrayMenuBuilder};
use crate::types::{TrayMenu, TrayMenuItems};

/// The tray's single menu and the shape it shows: idle, or tracking with its header lines.
///
/// The menu is handed to the tray once. A GNOME top bar does not pick up a replaced menu, so a
/// change of shape moves the same item handles in and out of this one menu instead.
pub struct TrayMenuShape<R: Runtime> {
    menu: Menu<R>,
    items: TrayMenuItems<R>,
    tracking: Mutex<bool>,
}

impl<R: Runtime> TrayMenuShape<R> {
    /// A menu in the idle shape.
    pub fn new(app: &AppHandle<R>) -> tauri::Result<TrayMenuShape<R>> {
        let items = TrayMenuBuilder::items(app)?;
        let menu = Menu::with_items(app, &Self::idle_items(&items))?;
        Ok(TrayMenuShape {
            menu,
            items,
            tracking: Mutex::new(false),
        })
    }

    pub fn menu(&self) -> &Menu<R> {
        &self.menu
    }

    /// Switches to `shape` when it is not shown yet; a tracking shape also sets its header.
    pub fn show(&self, shape: &TrayMenu) -> tauri::Result<()> {
        match shape {
            TrayMenu::Idle => self.switch(false)?,
            TrayMenu::Tracking {
                description,
                detail,
            } => {
                self.set_header_text(description, detail)?;
                self.switch(true)?;
            }
        }
        Ok(())
    }

    /// Changes the header lines, only while the tracking shape is shown.
    pub fn set_header(&self, description: &str, detail: &str) -> tauri::Result<()> {
        if *self.lock() {
            self.set_header_text(description, detail)?;
        }
        Ok(())
    }

    fn set_header_text(&self, description: &str, detail: &str) -> tauri::Result<()> {
        self.items
            .description
            .set_text(MenuLabel::literal(description))?;
        self.items.detail.set_text(MenuLabel::literal(detail))
    }

    fn switch(&self, tracking: bool) -> tauri::Result<()> {
        let mut shown = self.lock();
        if *shown == tracking {
            return Ok(());
        }
        let entering = if tracking {
            Self::tracking_items(&self.items)
        } else {
            Self::idle_items(&self.items)
        };
        // Emptied first, whatever it holds, so a failure partway cannot wedge later switches.
        for held in self.menu.items()? {
            self.menu.remove(&held)?;
        }
        self.menu.append_items(&entering)?;
        *shown = tracking;
        Ok(())
    }

    /// `▶  Start timer`; separator; `Open Tallyhour`; `Quit`.
    fn idle_items(items: &TrayMenuItems<R>) -> Vec<&dyn IsMenuItem<R>> {
        vec![
            &items.start,
            &items.first_separator,
            &items.open,
            &items.quit,
        ]
    }

    /// Description and detail (disabled); separator; `■  Stop timer`; separator;
    /// `Open Tallyhour`; `Quit`.
    fn tracking_items(items: &TrayMenuItems<R>) -> Vec<&dyn IsMenuItem<R>> {
        vec![
            &items.description,
            &items.detail,
            &items.first_separator,
            &items.stop,
            &items.second_separator,
            &items.open,
            &items.quit,
        ]
    }

    /// `apply` is only called from the tracking thread (the main thread never takes this lock),
    /// so holding it across main-thread round trips cannot deadlock.
    ///
    /// A poisoned lock still holds a usable flag, so it is taken over.
    fn lock(&self) -> std::sync::MutexGuard<'_, bool> {
        self.tracking
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
