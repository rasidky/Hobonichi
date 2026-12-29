mod core;
mod db;
mod features;
mod ipc;
mod workspace;

use tauri::Manager;
use tracing_subscriber::{fmt, EnvFilter};

use crate::ipc::notes::{
    folders_create, folders_delete, folders_list, folders_rename, notes_create, notes_duplicate,
    notes_empty_trash, notes_export, notes_export_many, notes_get, notes_import, notes_list,
    notes_move, notes_purge, notes_restore, notes_save, notes_search, notes_set_flags,
    notes_set_tags, notes_trash, tags_create, tags_delete, tags_list,
};
use crate::ipc::system::get_foundation_status;
use crate::ipc::tasks::{
    dashboard_task_stats, projects_archive, projects_create, projects_delete, projects_list,
    projects_restore, projects_update, tasks_archive, tasks_create, tasks_create_note,
    tasks_create_subtask, tasks_duplicate, tasks_get, tasks_link_note, tasks_list,
    tasks_list_for_note, tasks_purge, tasks_reorder, tasks_restore, tasks_set_tags, tasks_trash,
    tasks_unarchive, tasks_unlink_note, tasks_update, tasks_update_subtask,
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
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .map_err(|err| Box::<dyn std::error::Error>::from(err))?;

            let runtime = initialize(&app_data)?;
            app.manage(AppState { workspace: runtime });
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
            dashboard_task_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}