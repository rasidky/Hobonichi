use tauri::State;

use crate::core::error::CommandError;
use crate::features::search::models::{GlobalSearchInput, GlobalSearchResult, SearchIndexStatus};
use crate::features::search::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn global_search(
    state: State<'_, AppState>,
    input: GlobalSearchInput,
) -> Result<GlobalSearchResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| {
            service::sync_derived_indices(conn, &state.workspace.paths)?;
            service::global_search(conn, input)
        })
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn global_search_reindex(state: State<'_, AppState>) -> Result<SearchIndexStatus, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::reindex_all(conn, &state.workspace.paths))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn global_search_index_status(
    state: State<'_, AppState>,
) -> Result<SearchIndexStatus, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::index_status)
        .map_err(CommandError::from)
}