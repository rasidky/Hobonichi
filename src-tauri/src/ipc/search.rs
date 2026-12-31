use tauri::State;

use crate::core::error::CommandError;
use crate::features::search::models::{
    CreateSavedSearchInput, GlobalSearchInput, GlobalSearchResult, SearchBenchmarkResult,
    SearchIndexStatus, SavedSearch, UpdateSavedSearchInput,
};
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

#[tauri::command]
pub fn saved_searches_list(state: State<'_, AppState>) -> Result<Vec<SavedSearch>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_saved_searches)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn saved_searches_create(
    state: State<'_, AppState>,
    input: CreateSavedSearchInput,
) -> Result<SavedSearch, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_saved_search(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn saved_searches_update(
    state: State<'_, AppState>,
    input: UpdateSavedSearchInput,
) -> Result<SavedSearch, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_saved_search(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn saved_searches_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_saved_search(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn global_search_benchmark(state: State<'_, AppState>) -> Result<SearchBenchmarkResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| {
            service::sync_derived_indices(conn, &state.workspace.paths)?;
            service::benchmark_search(conn)
        })
        .map_err(CommandError::from)
}