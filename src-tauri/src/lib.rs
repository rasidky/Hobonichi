mod core;
mod db;
mod features;
mod ipc;
mod workspace;

use tauri::Manager;
use tracing_subscriber::{fmt, EnvFilter};

use crate::features::backup::service::BackupCoordinator;
use crate::ipc::backup::{
    backup_automation_overview, backup_cancel, backup_create, backup_delete_history,
    backup_destinations_delete, backup_destinations_list, backup_destinations_upsert,
    backup_integrity_report, backup_list, backup_overview, backup_poll_scheduler,
    backup_retention_apply, backup_retention_get, backup_retention_preview, backup_retention_update,
    backup_restore_execute, backup_restore_preview, backup_reveal_in_explorer, backup_run_on_exit,
    backup_schedule_get, backup_schedule_update, backup_set_pinned, backup_verify,
    backup_workspace_health, portability_workspace_root_get, portability_workspace_root_reset,
    portability_workspace_root_set, recovery_scan_directory,
};
use crate::ipc::calendar::{
    calendar_categories_create, calendar_categories_delete, calendar_categories_list,
    calendar_categories_update, calendar_events_create, calendar_events_delete,
    calendar_events_duplicate, calendar_events_get, calendar_events_list_range,
    calendar_events_reschedule, calendar_events_update, calendar_export_ics, calendar_import_ics,
    calendar_poll_reminders, calendar_tasks_create_for_date,
    calendar_tasks_reschedule,
};
use crate::ipc::files::{
    dashboard_file_stats, file_folders_create, file_folders_delete, file_folders_list,
    file_folders_rename, files_duplicate,
    files_export, files_export_many, files_get, files_import, files_import_directory, files_list,
    files_link_note, files_link_script, files_link_task, files_move, files_open, files_preview,
    files_purge, files_refresh_references, files_restore, files_reveal, files_search,
    files_set_flags, files_set_tags, files_trash, files_unlink_note, files_unlink_script,
    files_unlink_task, files_update,
};
use crate::ipc::journal::{
    journal_apply_template, journal_get_for_date, journal_list, journal_save, journal_search,
    journal_templates_create, journal_templates_delete, journal_templates_duplicate,
    journal_templates_list, journal_templates_update, journal_toggle_favorite,
};
use crate::ipc::notes::{
    folders_create, folders_delete, folders_list, folders_rename, notes_create, notes_duplicate,
    notes_empty_trash, notes_export, notes_export_many, notes_get, notes_import, notes_list,
    notes_move, notes_purge, notes_restore, notes_save, notes_search, notes_set_flags,
    notes_set_tags, notes_trash, tags_create, tags_delete, tags_list,
};
use crate::ipc::sql::{
    dashboard_sql_stats, sql_archive_daily, sql_create, sql_create_from_template, sql_duplicate,
    sql_export, sql_export_many, sql_folders_create, sql_folders_delete, sql_folders_list,
    sql_folders_rename, sql_get, sql_get_version, sql_import, sql_link_note, sql_link_task,
    sql_list, sql_list_archive_reports, sql_list_versions, sql_move, sql_purge, sql_restore,
    sql_restore_version, sql_save, sql_search, sql_set_flags, sql_set_tags, sql_templates_create,
    sql_templates_delete, sql_templates_duplicate, sql_templates_list, sql_templates_update,
    sql_trash, sql_unarchive, sql_unlink_note, sql_unlink_task,
};
use crate::ipc::planner::{
    dashboard_planner_stats, planner_activity_timeline, planner_create_review_journal,
    planner_habits_archive, planner_habits_create, planner_habits_list, planner_habits_toggle_log,
    planner_habits_update, planner_mood_get, planner_mood_set, planner_today_snapshot,
};
use crate::ipc::search::{
    global_search, global_search_benchmark, global_search_index_status, global_search_reindex,
    saved_searches_create, saved_searches_delete, saved_searches_list, saved_searches_update,
};
use crate::ipc::system::get_foundation_status;
use crate::ipc::tasks::{
    dashboard_task_stats, projects_archive, projects_create, projects_delete, projects_list,
    projects_restore, projects_update, tasks_archive, tasks_create, tasks_create_note,
    tasks_create_subtask, tasks_duplicate, tasks_get, tasks_link_note, tasks_list,
    tasks_list_for_note, tasks_poll_reminders, tasks_purge, tasks_reorder, tasks_restore,
    tasks_set_tags, tasks_trash, tasks_unarchive, tasks_unlink_note, tasks_update,
    tasks_update_subtask,
};
use crate::workspace::bootstrap::initialize;
use crate::workspace::state::AppState;

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,hobonichi=debug"));

    let _ = fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    init_tracing();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .map_err(|err| Box::<dyn std::error::Error>::from(err))?;

            let runtime = initialize(&app_data)?;
            app.manage(AppState {
                workspace: runtime,
                backup: BackupCoordinator::new(),
                app_data_dir: app_data,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_foundation_status,
            notes_list,
            notes_get,
            notes_create,
            notes_save,
            notes_set_flags,
            notes_move,
            notes_trash,
            notes_restore,
            notes_purge,
            notes_empty_trash,
            notes_duplicate,
            notes_set_tags,
            notes_search,
            notes_import,
            notes_export,
            notes_export_many,
            folders_list,
            folders_create,
            folders_rename,
            folders_delete,
            tags_list,
            tags_create,
            tags_delete,
            projects_list,
            projects_create,
            projects_update,
            projects_archive,
            projects_restore,
            projects_delete,
            tasks_list,
            tasks_get,
            tasks_create,
            tasks_update,
            tasks_create_subtask,
            tasks_update_subtask,
            tasks_reorder,
            tasks_duplicate,
            tasks_trash,
            tasks_restore,
            tasks_archive,
            tasks_unarchive,
            tasks_purge,
            tasks_set_tags,
            tasks_link_note,
            tasks_unlink_note,
            tasks_create_note,
            tasks_list_for_note,
            tasks_poll_reminders,
            dashboard_task_stats,
            sql_folders_list,
            sql_folders_create,
            sql_folders_rename,
            sql_folders_delete,
            sql_list,
            sql_get,
            sql_create,
            sql_save,
            sql_move,
            sql_set_flags,
            sql_trash,
            sql_restore,
            sql_purge,
            sql_duplicate,
            sql_set_tags,
            sql_search,
            sql_import,
            sql_export,
            sql_export_many,
            sql_list_versions,
            sql_get_version,
            sql_restore_version,
            sql_templates_list,
            sql_templates_create,
            sql_templates_update,
            sql_templates_delete,
            sql_templates_duplicate,
            sql_create_from_template,
            sql_list_archive_reports,
            sql_archive_daily,
            sql_unarchive,
            sql_link_note,
            sql_unlink_note,
            sql_link_task,
            sql_unlink_task,
            dashboard_sql_stats,
            file_folders_list,
            file_folders_create,
            file_folders_rename,
            file_folders_delete,
            files_list,
            files_get,
            files_update,
            files_move,
            files_set_flags,
            files_set_tags,
            files_trash,
            files_restore,
            files_purge,
            files_duplicate,
            files_import,
            files_import_directory,
            files_search,
            files_export,
            files_export_many,
            files_refresh_references,
            files_open,
            files_reveal,
            files_preview,
            files_link_note,
            files_unlink_note,
            files_link_task,
            files_unlink_task,
            files_link_script,
            files_unlink_script,
            dashboard_file_stats,
            calendar_categories_list,
            calendar_categories_create,
            calendar_categories_update,
            calendar_categories_delete,
            calendar_events_list_range,
            calendar_events_get,
            calendar_events_create,
            calendar_events_update,
            calendar_events_delete,
            calendar_events_duplicate,
            calendar_events_reschedule,
            calendar_tasks_reschedule,
            calendar_tasks_create_for_date,
            calendar_import_ics,
            calendar_export_ics,
            calendar_poll_reminders,
            journal_get_for_date,
            journal_save,
            journal_list,
            journal_search,
            journal_toggle_favorite,
            journal_apply_template,
            journal_templates_list,
            journal_templates_create,
            journal_templates_update,
            journal_templates_delete,
            journal_templates_duplicate,
            planner_today_snapshot,
            planner_habits_list,
            planner_habits_create,
            planner_habits_update,
            planner_habits_archive,
            planner_habits_toggle_log,
            planner_mood_set,
            planner_mood_get,
            planner_activity_timeline,
            planner_create_review_journal,
            dashboard_planner_stats,
            global_search,
            global_search_reindex,
            global_search_index_status,
            global_search_benchmark,
            saved_searches_list,
            saved_searches_create,
            saved_searches_update,
            saved_searches_delete,
            backup_overview,
            backup_create,
            backup_cancel,
            backup_list,
            backup_verify,
            backup_set_pinned,
            backup_delete_history,
            backup_reveal_in_explorer,
            backup_restore_preview,
            backup_restore_execute,
            backup_workspace_health,
            recovery_scan_directory,
            backup_automation_overview,
            backup_destinations_list,
            backup_destinations_upsert,
            backup_destinations_delete,
            backup_schedule_get,
            backup_schedule_update,
            backup_retention_get,
            backup_retention_update,
            backup_retention_preview,
            backup_retention_apply,
            backup_poll_scheduler,
            backup_run_on_exit,
            backup_integrity_report,
            portability_workspace_root_get,
            portability_workspace_root_set,
            portability_workspace_root_reset,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}