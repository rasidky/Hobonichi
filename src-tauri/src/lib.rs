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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}