use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::core::error::CommandError;
use crate::features::files::models::*;
use crate::features::files::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn file_folders_list(state: State<'_, AppState>) -> Result<Vec<FileFolder>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_folders)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn file_folders_create(
    state: State<'_, AppState>,
    input: CreateFolderInput,
) -> Result<FileFolder, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_folder(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn file_folders_rename(
    state: State<'_, AppState>,
    input: RenameFolderInput,
) -> Result<FileFolder, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::rename_folder(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn file_folders_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_folder(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_list(
    state: State<'_, AppState>,
    input: Option<ListFilesInput>,
) -> Result<Vec<FileSummary>, CommandError> {
    let input = input.unwrap_or_default();
    state
        .workspace
        .database
        .with_conn(|conn| service::list_files(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_get(state: State<'_, AppState>, id: String) -> Result<FileDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::get_file(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_update(
    state: State<'_, AppState>,
    input: UpdateFileInput,
) -> Result<FileSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_file(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_move(
    state: State<'_, AppState>,
    input: MoveFileInput,
) -> Result<FileSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::move_file(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_set_flags(
    state: State<'_, AppState>,
    input: FileFlagsInput,
) -> Result<FileSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::set_flags(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_set_tags(
    state: State<'_, AppState>,
    input: SetFileTagsInput,
) -> Result<FileSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::set_tags(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_trash(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::trash_file(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_restore(state: State<'_, AppState>, id: String) -> Result<FileSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::restore_file(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_purge(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::purge_file(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_duplicate(state: State<'_, AppState>, id: String) -> Result<FileSummary, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::duplicate_file(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_import(
    state: State<'_, AppState>,
    input: ImportFilesInput,
) -> Result<ImportFilesResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::import_files(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_import_directory(
    state: State<'_, AppState>,
    input: ImportDirectoryInput,
) -> Result<ImportFilesResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::import_directory(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_search(state: State<'_, AppState>, query: String) -> Result<SearchResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::search(conn, &query))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_export(
    state: State<'_, AppState>,
    input: ExportFileInput,
) -> Result<ExportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::export_file(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_export_many(
    state: State<'_, AppState>,
    input: ExportFilesInput,
) -> Result<ExportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::export_files(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_refresh_references(state: State<'_, AppState>) -> Result<usize, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::refresh_references(conn, &ws.paths))
        .map_err(CommandError::from)
}

/// Opens a vault file with the OS default handler (explicit user action).
#[tauri::command]
pub fn files_open(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    let ws = &state.workspace;
    let path = ws
        .database
        .with_conn(|conn| service::resolve_path(conn, &ws.paths, &id))
        .map_err(CommandError::from)?;
    app.opener()
        .open_path(&path, None::<&str>)
        .map_err(|e| CommandError::from(crate::core::error::AppError::msg(e.to_string())))?;
    Ok(())
}

#[tauri::command]
pub fn files_reveal(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    let ws = &state.workspace;
    let path = ws
        .database
        .with_conn(|conn| service::resolve_path(conn, &ws.paths, &id))
        .map_err(CommandError::from)?;
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", path))
            .spawn()
            .map_err(|e| CommandError::from(crate::core::error::AppError::Io(e)))?;
        return Ok(());
    }
    #[cfg(not(target_os = "windows"))]
    {
        let parent = std::path::Path::new(&path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or(path.clone());
        app.opener()
            .open_path(&parent, None::<&str>)
            .map_err(|e| CommandError::from(crate::core::error::AppError::msg(e.to_string())))?;
        Ok(())
    }
}

#[tauri::command]
pub fn files_preview(
    state: State<'_, AppState>,
    id: String,
) -> Result<FilePreview, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::file_preview(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_link_note(state: State<'_, AppState>, input: FileLinkNoteInput) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::link_file_note(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_unlink_note(
    state: State<'_, AppState>,
    input: FileLinkNoteInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unlink_file_note(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_link_task(state: State<'_, AppState>, input: FileLinkTaskInput) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::link_file_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_unlink_task(
    state: State<'_, AppState>,
    input: FileLinkTaskInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unlink_file_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_link_script(
    state: State<'_, AppState>,
    input: FileLinkScriptInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::link_file_script(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn files_unlink_script(
    state: State<'_, AppState>,
    input: FileLinkScriptInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unlink_file_script(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn dashboard_file_stats(
    state: State<'_, AppState>,
) -> Result<DashboardFileStats, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::dashboard_file_stats(conn, &ws.paths))
        .map_err(CommandError::from)
}