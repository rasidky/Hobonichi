use tauri::State;

use crate::core::error::CommandError;
use crate::features::sql::models::*;
use crate::features::sql::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn sql_folders_list(state: State<'_, AppState>) -> Result<Vec<SqlFolder>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_folders)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_folders_create(
    state: State<'_, AppState>,
    input: CreateFolderInput,
) -> Result<SqlFolder, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_folder(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_folders_rename(
    state: State<'_, AppState>,
    input: RenameFolderInput,
) -> Result<SqlFolder, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::rename_folder(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_folders_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_folder(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_list(
    state: State<'_, AppState>,
    input: Option<ListScriptsInput>,
) -> Result<Vec<ScriptSummary>, CommandError> {
    let input = input.unwrap_or_default();
    state
        .workspace
        .database
        .with_conn(|conn| service::list_scripts(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_get(state: State<'_, AppState>, id: String) -> Result<ScriptDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::get_script(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_create(
    state: State<'_, AppState>,
    input: CreateScriptInput,
) -> Result<ScriptDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::create_script(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_save(
    state: State<'_, AppState>,
    input: SaveScriptInput,
) -> Result<ScriptDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::save_script(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_move(
    state: State<'_, AppState>,
    input: MoveScriptInput,
) -> Result<ScriptSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::move_script(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_set_flags(
    state: State<'_, AppState>,
    input: ScriptFlagsInput,
) -> Result<ScriptSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::set_script_flags(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_trash(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::trash_script(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_restore(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::restore_script(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_purge(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::purge_script(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_duplicate(state: State<'_, AppState>, id: String) -> Result<ScriptDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::duplicate_script(conn, &ws.paths, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_set_tags(
    state: State<'_, AppState>,
    input: SetScriptTagsInput,
) -> Result<ScriptSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::set_script_tags(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_search(state: State<'_, AppState>, query: String) -> Result<SearchResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::search(conn, &query))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_import(
    state: State<'_, AppState>,
    files: Vec<String>,
) -> Result<ImportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::import_sql_files(conn, &ws.paths, files))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_export(
    state: State<'_, AppState>,
    input: ExportScriptInput,
) -> Result<ExportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::export_script(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_export_many(
    state: State<'_, AppState>,
    input: ExportScriptsInput,
) -> Result<ExportResult, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::export_scripts(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_list_versions(
    state: State<'_, AppState>,
    script_id: String,
) -> Result<Vec<ScriptVersionSummary>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::list_script_versions(conn, &script_id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_get_version(
    state: State<'_, AppState>,
    id: String,
) -> Result<ScriptVersionDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::get_script_version(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_restore_version(
    state: State<'_, AppState>,
    input: RestoreScriptVersionInput,
) -> Result<ScriptDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::restore_script_version(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_templates_list(state: State<'_, AppState>) -> Result<Vec<SqlTemplate>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_templates)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_templates_create(
    state: State<'_, AppState>,
    input: CreateSqlTemplateInput,
) -> Result<SqlTemplate, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_template(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_templates_update(
    state: State<'_, AppState>,
    input: UpdateSqlTemplateInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_template(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_templates_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_template(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_templates_duplicate(
    state: State<'_, AppState>,
    id: String,
) -> Result<SqlTemplate, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::duplicate_template(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_create_from_template(
    state: State<'_, AppState>,
    input: CreateScriptFromTemplateInput,
    client_local_date: String,
) -> Result<ScriptDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| {
            service::create_script_from_template(conn, &ws.paths, input, &client_local_date)
        })
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_list_archive_reports(
    state: State<'_, AppState>,
) -> Result<Vec<SqlArchiveDailyReport>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_archive_reports)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_archive_daily(
    state: State<'_, AppState>,
    input: ArchiveDailyScriptsInput,
) -> Result<ArchiveDailyScriptsResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::archive_daily_scripts(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_unarchive(state: State<'_, AppState>, id: String) -> Result<ScriptSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unarchive_script(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_link_note(
    state: State<'_, AppState>,
    input: ScriptLinkNoteInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::link_script_note(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_unlink_note(
    state: State<'_, AppState>,
    input: ScriptLinkNoteInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unlink_script_note(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_link_task(
    state: State<'_, AppState>,
    input: ScriptLinkTaskInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::link_script_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn sql_unlink_task(
    state: State<'_, AppState>,
    input: ScriptLinkTaskInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unlink_script_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn dashboard_sql_stats(state: State<'_, AppState>) -> Result<DashboardSqlStats, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::dashboard_sql_stats)
        .map_err(CommandError::from)
}