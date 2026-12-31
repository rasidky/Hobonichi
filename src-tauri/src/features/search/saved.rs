use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::features::search::models::{CreateSavedSearchInput, SavedSearch, UpdateSavedSearchInput};

pub fn list_saved(conn: &Connection) -> AppResult<Vec<SavedSearch>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, query, sort_order, created_at, updated_at
         FROM saved_searches ORDER BY sort_order ASC, name COLLATE NOCASE ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(SavedSearch {
            id: row.get(0)?,
            name: row.get(1)?,
            query: row.get(2)?,
            sort_order: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn create_saved(conn: &Connection, input: CreateSavedSearchInput) -> AppResult<SavedSearch> {
    let name = input.name.trim();
    let query = input.query.trim();
    if name.is_empty() || query.is_empty() {
        return Err(AppError::validation("name and query are required"));
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let sort_order = input.sort_order.unwrap_or(0);
    conn.execute(
        "INSERT INTO saved_searches (id, name, query, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, name, query, sort_order, now, now],
    )?;
    Ok(SavedSearch {
        id,
        name: name.into(),
        query: query.into(),
        sort_order,
        created_at: now.clone(),
        updated_at: now,
    })
}

pub fn update_saved(conn: &Connection, input: UpdateSavedSearchInput) -> AppResult<SavedSearch> {
    let existing = get_saved(conn, &input.id)?;
    let name = input.name.as_deref().map(str::trim).unwrap_or(&existing.name);
    let query = input.query.as_deref().map(str::trim).unwrap_or(&existing.query);
    if name.is_empty() || query.is_empty() {
        return Err(AppError::validation("name and query are required"));
    }
    let sort_order = input.sort_order.unwrap_or(existing.sort_order);
    let now = Utc::now().to_rfc3339();
    let updated = conn.execute(
        "UPDATE saved_searches SET name = ?2, query = ?3, sort_order = ?4, updated_at = ?5 WHERE id = ?1",
        params![input.id, name, query, sort_order, now],
    )?;
    if updated == 0 {
        return Err(AppError::not_found("saved search not found"));
    }
    Ok(SavedSearch {
        id: existing.id,
        name: name.to_string(),
        query: query.to_string(),
        sort_order,
        created_at: existing.created_at,
        updated_at: now,
    })
}

pub fn delete_saved(conn: &Connection, id: &str) -> AppResult<()> {
    let n = conn.execute("DELETE FROM saved_searches WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found("saved search not found"));
    }
    Ok(())
}

fn get_saved(conn: &Connection, id: &str) -> AppResult<SavedSearch> {
    conn.query_row(
        "SELECT id, name, query, sort_order, created_at, updated_at FROM saved_searches WHERE id = ?1",
        [id],
        |row| {
            Ok(SavedSearch {
                id: row.get(0)?,
                name: row.get(1)?,
                query: row.get(2)?,
                sort_order: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        },
    )
    .map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => AppError::not_found("saved search not found"),
        other => AppError::from(other),
    })
}