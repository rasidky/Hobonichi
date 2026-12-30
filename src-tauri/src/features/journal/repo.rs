use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::features::journal::models::{
    JournalEntrySummary, JournalLink, JournalSearchHit, JournalTemplate,
};
use crate::features::notes::models::Tag;
use crate::features::notes::repo::{self as notes_repo, build_fts_query};

pub struct EntryRow {
    pub id: String,
    pub entry_date: String,
    pub title: String,
    pub file_path: String,
    pub content_hash: String,
    pub excerpt: String,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
    pub body_legacy: String,
}

pub fn get_by_date(conn: &Connection, entry_date: &str) -> AppResult<Option<EntryRow>> {
    conn.query_row(
        "SELECT id, entry_date, title, COALESCE(file_path,''), content_hash, excerpt, is_favorite,
                COALESCE(created_at, updated_at), updated_at, COALESCE(body,'')
         FROM journal_entries WHERE entry_date = ?1 AND deleted_at IS NULL",
        [entry_date],
        map_entry_row,
    )
    .ok()
    .transpose()
    .map_err(Into::into)
}

pub fn get_by_id(conn: &Connection, id: &str) -> AppResult<EntryRow> {
    conn.query_row(
        "SELECT id, entry_date, title, COALESCE(file_path,''), content_hash, excerpt, is_favorite,
                COALESCE(created_at, updated_at), updated_at, COALESCE(body,'')
         FROM journal_entries WHERE id = ?1 AND deleted_at IS NULL",
        [id],
        map_entry_row,
    )
    .map_err(Into::into)
}

fn map_entry_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<EntryRow> {
    Ok(EntryRow {
        id: row.get(0)?,
        entry_date: row.get(1)?,
        title: row.get(2)?,
        file_path: row.get(3)?,
        content_hash: row.get(4)?,
        excerpt: row.get(5)?,
        is_favorite: row.get::<_, i64>(6)? != 0,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
        body_legacy: row.get(9)?,
    })
}

pub fn insert_entry(conn: &Connection, row: &EntryRow) -> AppResult<()> {
    conn.execute(
        "INSERT INTO journal_entries (
            id, entry_date, title, body, file_path, content_hash, excerpt, is_favorite, created_at, updated_at
        ) VALUES (?1,?2,?3,'',?4,?5,?6,?7,?8,?9)",
        params![
            row.id,
            row.entry_date,
            row.title,
            row.file_path,
            row.content_hash,
            row.excerpt,
            if row.is_favorite { 1 } else { 0 },
            row.created_at,
            row.updated_at,
        ],
    )?;
    Ok(())
}

pub fn update_entry_meta(
    conn: &Connection,
    id: &str,
    title: &str,
    hash: &str,
    excerpt: &str,
    updated_at: &str,
) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE journal_entries SET title = ?2, content_hash = ?3, excerpt = ?4, updated_at = ?5
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, title, hash, excerpt, updated_at],
    )?;
    if n == 0 {
        return Err(AppError::not_found("journal entry not found"));
    }
    Ok(())
}

pub fn set_favorite(conn: &Connection, id: &str, fav: bool) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE journal_entries SET is_favorite = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, if fav { 1 } else { 0 }, Utc::now().to_rfc3339()],
    )?;
    if n == 0 {
        return Err(AppError::not_found("journal entry not found"));
    }
    Ok(())
}

pub fn list_entries(
    conn: &Connection,
    from_date: Option<&str>,
    to_date: Option<&str>,
    favorites_only: bool,
) -> AppResult<Vec<JournalEntrySummary>> {
    let mut sql = String::from(
        "SELECT id, entry_date, title, excerpt, is_favorite, updated_at FROM journal_entries
         WHERE deleted_at IS NULL",
    );
    if favorites_only {
        sql.push_str(" AND is_favorite = 1");
    }
    if from_date.is_some() {
        sql.push_str(" AND entry_date >= ?1");
    }
    if to_date.is_some() {
        sql.push_str(if from_date.is_some() {
            " AND entry_date <= ?2"
        } else {
            " AND entry_date <= ?1"
        });
    }
    sql.push_str(" ORDER BY entry_date DESC");
    let mut stmt = conn.prepare(&sql)?;
    let rows = match (from_date, to_date) {
        (Some(f), Some(t)) => stmt.query_map(params![f, t], map_summary)?,
        (Some(f), None) => stmt.query_map(params![f], map_summary)?,
        (None, Some(t)) => stmt.query_map(params![t], map_summary)?,
        (None, None) => stmt.query_map([], map_summary)?,
    };
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

fn map_summary(row: &rusqlite::Row<'_>) -> rusqlite::Result<JournalEntrySummary> {
    Ok(JournalEntrySummary {
        id: row.get(0)?,
        entry_date: row.get(1)?,
        title: row.get(2)?,
        excerpt: row.get(3)?,
        is_favorite: row.get::<_, i64>(4)? != 0,
        updated_at: row.get(5)?,
    })
}

pub fn fts_upsert(conn: &Connection, entry_id: &str, title: &str, excerpt: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM journal_entries_fts WHERE entry_id = ?1",
        [entry_id],
    )?;
    conn.execute(
        "INSERT INTO journal_entries_fts (entry_id, title, excerpt) VALUES (?1, ?2, ?3)",
        params![entry_id, title, excerpt],
    )?;
    Ok(())
}

pub fn search(conn: &Connection, raw: &str, limit: i64) -> AppResult<Vec<JournalSearchHit>> {
    let Some(q) = build_fts_query(raw) else {
        return Ok(vec![]);
    };
    let mut stmt = conn.prepare(
        "SELECT f.entry_id, j.entry_date, j.title,
                snippet(journal_entries_fts, 1, char(1), char(1), '…', 12)
         FROM journal_entries_fts f
         JOIN journal_entries j ON j.id = f.entry_id
         WHERE journal_entries_fts MATCH ?1 AND j.deleted_at IS NULL
         ORDER BY rank LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![q, limit], |row| {
        Ok(JournalSearchHit {
            entry_id: row.get(0)?,
            entry_date: row.get(1)?,
            title: row.get(2)?,
            snippet: row.get(3)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn set_tags(conn: &Connection, entry_id: &str, tag_ids: &[String]) -> AppResult<()> {
    conn.execute(
        "DELETE FROM tag_links WHERE entity_type = 'journal' AND entity_id = ?1",
        [entry_id],
    )?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO tag_links (tag_id, entity_type, entity_id) VALUES (?1, 'journal', ?2)",
            params![tag_id, entry_id],
        )?;
    }
    Ok(())
}

pub fn tags_for_entry(conn: &Connection, entry_id: &str) -> AppResult<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color
         FROM tag_links l JOIN tags t ON t.id = l.tag_id
         WHERE l.entity_type = 'journal' AND l.entity_id = ?1
         ORDER BY t.name ASC",
    )?;
    let rows = stmt.query_map([entry_id], |row| {
        Ok(Tag {
            id: row.get(0)?,
            name: row.get(1)?,
            color: row.get(2)?,
            note_count: 0i64,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn list_links(conn: &Connection, journal_id: &str) -> AppResult<Vec<JournalLink>> {
    let mut stmt = conn.prepare(
        "SELECT entity_type, entity_id FROM journal_links WHERE journal_id = ?1",
    )?;
    let rows = stmt.query_map([journal_id], |row| {
        Ok(JournalLink {
            entity_type: row.get(0)?,
            entity_id: row.get(1)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn list_templates(conn: &Connection) -> AppResult<Vec<JournalTemplate>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, description, body_template, is_system, is_default_daily, sort_order
         FROM journal_templates WHERE deleted_at IS NULL ORDER BY sort_order ASC, name ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(JournalTemplate {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            body_template: row.get(3)?,
            is_system: row.get::<_, i64>(4)? != 0,
            is_default_daily: row.get::<_, i64>(5)? != 0,
            sort_order: row.get(6)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn insert_template(
    conn: &Connection,
    name: &str,
    description: &str,
    body: &str,
    is_system: bool,
    is_default: bool,
    sort_order: i64,
) -> AppResult<JournalTemplate> {
    if is_default {
        conn.execute(
            "UPDATE journal_templates SET is_default_daily = 0 WHERE deleted_at IS NULL",
            [],
        )?;
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO journal_templates (id, name, description, body_template, is_system, is_default_daily, sort_order, created_at, updated_at)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?8)",
        params![
            id,
            name,
            description,
            body,
            if is_system { 1 } else { 0 },
            if is_default { 1 } else { 0 },
            sort_order,
            now,
        ],
    )?;
    Ok(JournalTemplate {
        id,
        name: name.to_string(),
        description: description.to_string(),
        body_template: body.to_string(),
        is_system,
        is_default_daily: is_default,
        sort_order,
    })
}

pub fn get_template(conn: &Connection, id: &str) -> AppResult<JournalTemplate> {
    conn.query_row(
        "SELECT id, name, description, body_template, is_system, is_default_daily, sort_order
         FROM journal_templates WHERE id = ?1 AND deleted_at IS NULL",
        [id],
        |row| {
            Ok(JournalTemplate {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                body_template: row.get(3)?,
                is_system: row.get::<_, i64>(4)? != 0,
                is_default_daily: row.get::<_, i64>(5)? != 0,
                sort_order: row.get(6)?,
            })
        },
    )
    .map_err(Into::into)
}

pub fn update_template(
    conn: &Connection,
    id: &str,
    name: &str,
    description: &str,
    body: &str,
    is_default: bool,
) -> AppResult<()> {
    if is_default {
        conn.execute(
            "UPDATE journal_templates SET is_default_daily = 0 WHERE deleted_at IS NULL",
            [],
        )?;
    }
    let now = Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE journal_templates SET name = ?2, description = ?3, body_template = ?4,
            is_default_daily = ?5, updated_at = ?6
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, name, description, body, if is_default { 1 } else { 0 }, now],
    )?;
    if n == 0 {
        return Err(AppError::not_found("template not found"));
    }
    Ok(())
}

pub fn delete_template(conn: &Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE journal_templates SET deleted_at = ?2 WHERE id = ?1 AND is_system = 0",
        params![id, now],
    )?;
    if n == 0 {
        return Err(AppError::validation("cannot delete system template"));
    }
    Ok(())
}

pub fn template_count(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM journal_templates WHERE deleted_at IS NULL",
        [],
        |row| row.get(0),
    )
    .map_err(Into::into)
}