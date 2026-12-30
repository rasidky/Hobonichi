use tauri::State;

use crate::core::error::CommandError;
use crate::features::journal::models::{
    ApplyTemplateInput, CreateJournalTemplateInput, GetJournalByDateInput, JournalEntryDetail,
    JournalEntrySummary, JournalSearchHit, JournalTemplate, ListJournalInput, SaveJournalInput,
    UpdateJournalTemplateInput,
};
use crate::features::journal::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn journal_get_for_date(
    state: State<'_, AppState>,
    input: GetJournalByDateInput,
) -> Result<JournalEntryDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::get_or_create_for_date(conn, &state.workspace.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_save(
    state: State<'_, AppState>,
    input: SaveJournalInput,
) -> Result<JournalEntryDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::save_entry(conn, &state.workspace.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_list(
    state: State<'_, AppState>,
    input: ListJournalInput,
) -> Result<Vec<JournalEntrySummary>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::list_entries(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_search(state: State<'_, AppState>, query: String) -> Result<Vec<JournalSearchHit>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::search(conn, &query))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_toggle_favorite(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::toggle_favorite(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_apply_template(
    state: State<'_, AppState>,
    input: ApplyTemplateInput,
) -> Result<JournalEntryDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::apply_template(conn, &state.workspace.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_templates_list(state: State<'_, AppState>) -> Result<Vec<JournalTemplate>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_templates)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_templates_create(
    state: State<'_, AppState>,
    input: CreateJournalTemplateInput,
) -> Result<JournalTemplate, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_template(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_templates_update(
    state: State<'_, AppState>,
    input: UpdateJournalTemplateInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_template(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_templates_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_template(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn journal_templates_duplicate(
    state: State<'_, AppState>,
    id: String,
) -> Result<JournalTemplate, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::duplicate_template(conn, &id))
        .map_err(CommandError::from)
}