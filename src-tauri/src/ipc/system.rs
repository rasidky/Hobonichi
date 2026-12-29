use serde::Serialize;
use tauri::State;

use crate::core::error::CommandError;
use crate::workspace::state::AppState;

#[derive(Debug, Serialize)]
pub struct FoundationStatus {
    pub workspace_root: String,
    pub database_path: String,
    pub applied_migrations: Vec<String>,
    pub schema_tables: Vec<String>,
}

#[tauri::command]
pub fn get_foundation_status(
    state: State<'_, AppState>,
) -> Result<FoundationStatus, CommandError> {
    let workspace = &state.workspace;
    let applied_migrations = workspace
        .database
        .applied_migrations()
        .map_err(CommandError::from)?;

    let schema_tables = workspace
        .database
        .with_conn(|conn| list_user_tables(conn))
        .map_err(CommandError::from)?;

    Ok(FoundationStatus {
        workspace_root: workspace.paths.root.display().to_string(),
        database_path: workspace.paths.database.display().to_string(),
        applied_migrations,
        schema_tables,
    })
}

fn list_user_tables(
    conn: &rusqlite::Connection,
) -> Result<Vec<String>, crate::core::error::AppError> {
    let mut stmt = conn.prepare(
        "SELECT name FROM sqlite_master
         WHERE type = 'table'
           AND name NOT LIKE 'sqlite_%'
         ORDER BY name ASC",
    )?;
    let names = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(names)
}