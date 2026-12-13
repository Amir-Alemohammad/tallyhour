use tauri::{Builder, Runtime};

use crate::commands::{catalog, entries, settings, timer};

/// The one list of commands the UI can invoke.
pub struct CommandRegistry;

impl CommandRegistry {
    pub fn attach<R: Runtime>(builder: Builder<R>) -> Builder<R> {
        builder.invoke_handler(tauri::generate_handler![
            timer::get_running,
            timer::start_timer,
            timer::stop_timer,
            timer::discard_timer,
            timer::update_running,
            timer::continue_entry,
            entries::create_entry,
            entries::update_entry,
            entries::delete_entry,
            entries::restore_entry,
            entries::list_recent,
            entries::week_total,
            catalog::list_projects,
            catalog::list_tags,
            catalog::create_project,
            catalog::create_tag,
            settings::get_theme,
            settings::set_theme,
        ])
    }
}
