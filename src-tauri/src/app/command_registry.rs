use tauri::{Builder, Runtime};

use crate::commands::{
    app_control, backups, calendar, catalog, entries, exports, idle, imports, month_overrides,
    projects, reports, salary, settings, tags, time_zone, timer,
};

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
            time_zone::get_time_zone,
            time_zone::list_time_zones,
            time_zone::set_time_zone,
            settings::get_settings,
            settings::save_settings,
            settings::get_database_path,
            projects::get_projects_page,
            projects::add_project,
            projects::edit_project,
            projects::set_project_archived,
            projects::delete_project,
            tags::list_tag_rows,
            tags::delete_tag,
            month_overrides::list_month_overrides,
            month_overrides::set_month_override,
            month_overrides::remove_month_override,
            calendar::calendar_week,
            reports::get_report,
            reports::report_presets,
            reports::shift_period,
            salary::salary_preview,
            exports::export_preview,
            exports::export_file,
            imports::import_clockify_pick,
            imports::import_clockify_preview,
            imports::import_clockify_commit,
            imports::import_clockify_cancel,
            backups::backup_save,
            backups::restore_pick,
            backups::restore_confirm,
            backups::restore_cancel,
            idle::pending_idle,
            idle::resolve_idle,
            app_control::quit_app,
        ])
    }
}
