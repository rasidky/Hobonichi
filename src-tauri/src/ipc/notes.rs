use tauri::State;

use crate::core::error::CommandError;
use crate::features::notes::models::*;
use crate::features::notes::service;
use crate::workspace::state::AppState;

// ---------------------------------------------------------------------------
// Notes
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn notes_list(
    state: State<'_, AppState>,
    input: Option<ListNotesInput>,
) -> Result<Vec<NoteSummary>, CommandError> {
    let filter = input.unwrap_or_default();
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::list_notes(conn, &filter))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_get(state: State<'_, AppState>, id: String) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::get_note(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_create(
    state: State<'_, AppState>,
    input: CreateNoteInput,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::create_note(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_save(
    state: State<'_, AppState>,
    input: SaveNoteInput,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::save_note(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_set_flags(
    state: State<'_, AppState>,
    input: NoteFlagsInput,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::set_note_flags(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_move(
    state: State<'_, AppState>,
    input: MoveNoteInput,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::move_note(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_trash(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::trash_note(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_restore(
    state: State<'_, AppState>,
    id: String,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::restore_note(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_purge(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::purge_note(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_empty_trash(state: State<'_, AppState>) -> Result<usize, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::empty_trash(conn, &ws.paths))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_duplicate(
    state: State<'_, AppState>,
    id: String,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::duplicate_note(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_set_tags(
    state: State<'_, AppState>,
    input: SetNoteTagsInput,
) -> Result<NoteDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::set_note_tags(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

// ---------------------------------------------------------------------------
// Search, folders, tags
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn notes_search(
    state: State<'_, AppState>,
    query: String,
    include_trash: Option<bool>,
) -> Result<SearchResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::search(conn, &query, include_trash.unwrap_or(false)))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn folders_list(state: State<'_, AppState>) -> Result<Vec<Folder>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_folders)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn folders_create(
    state: State<'_, AppState>,
    input: CreateFolderInput,
) -> Result<Folder, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_folder(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn folders_rename(
    state: State<'_, AppState>,
    input: RenameFolderInput,
) -> Result<Folder, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::rename_folder(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn folders_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_folder(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tags_list(state: State<'_, AppState>) -> Result<Vec<Tag>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_tags)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tags_create(
    state: State<'_, AppState>,
    input: CreateTagInput,
) -> Result<Tag, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_tag(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tags_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_tag(conn, &id))
        .map_err(CommandError::from)
}

// ---------------------------------------------------------------------------
// Import / export (paths picked by the frontend through the dialog plugin)
// ---------------------------------------------------------------------------

#[tauri::command]
pub fn notes_import(
    state: State<'_, AppState>,
    files: Vec<String>,
) -> Result<ImportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::import_markdown(conn, &ws.paths, &files))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_export(
    state: State<'_, AppState>,
    input: ExportNoteInput,
) -> Result<ExportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::export_note(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn notes_export_many(
    state: State<'_, AppState>,
    input: ExportNotesInput,
) -> Result<ExportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::export_notes(conn, &ws.paths, input))
        .map_err(CommandError::from)
}
