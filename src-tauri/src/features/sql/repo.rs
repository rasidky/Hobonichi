use std::collections::HashMap;

use chrono::{SecondsFormat, Utc};
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use rusqlite::types::Value;

use crate::core::error::{AppError, AppResult};
use crate::features::notes::models::Tag;
use crate::features::sql::models::{
    LinkedNoteSummary, LinkedTaskSummary, ListScriptsInput, ScriptSummary, SearchHit,
    ScriptVersionDetail, ScriptVersionSummary, SqlArchiveDailyReport, SqlFolder, SqlTemplate,
};

const SCRIPT_COLS: &str = "s.id, s.title, s.dialect, s.db_version, s.category_id, s.is_favorite, \
    s.created_at, s.updated_at, s.deleted_at, s.archived_at, s.description, s.file_path, s.content_hash";

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

#[derive(Debug, Clone)]
pub struct ScriptRow {
    pub id: String,
    pub title: String,
    pub dialect: String,
    pub db_version: Option<String>,
    pub category_id: Option<String>,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub archived_at: Option<String>,
    pub description: String,
    pub file_path: Option<String>,
    pub content_hash: String,
    pub body_legacy: String,
}

impl ScriptRow {
    pub fn to_summary(&self, tags: Vec<Tag>) -> ScriptSummary {
        ScriptSummary {
            id: self.id.clone(),
            title: self.title.clone(),
            dialect: self.dialect.clone(),
            db_version: self.db_version.clone(),
            folder_id: self.category_id.clone(),
            is_favorite: self.is_favorite,
            created_at: self.created_at.clone(),
            updated_at: self.updated_at.clone(),
            deleted_at: self.deleted_at.clone(),
            archived_at: self.archived_at.clone(),
            description: self.description.clone(),
            tags,
        }
    }
}

pub fn with_tx<T>(
    conn: &Connection,
    f: impl FnOnce(&Connection) -> AppResult<T>,
) -> AppResult<T> {
    let tx = conn.unchecked_transaction()?;
    let out = f(&tx)?;
    tx.commit()?;
    Ok(out)
}

fn row_to_script(row: &rusqlite::Row<'_>) -> rusqlite::Result<ScriptRow> {
    Ok(ScriptRow {
        id: row.get(0)?,
        title: row.get(1)?,
        dialect: row.get(2)?,
        db_version: row.get(3)?,
        category_id: row.get(4)?,
        is_favorite: row.get::<_, i64>(5)? != 0,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
        deleted_at: row.get(8)?,
        archived_at: row.get(9)?,
        description: row.get(10)?,
        file_path: row.get(11)?,
        content_hash: row.get(12)?,
        body_legacy: row.get(13)?,
    })
}

// Folders (sql_categories)
fn row_to_folder(row: &rusqlite::Row<'_>) -> rusqlite::Result<SqlFolder> {
    Ok(SqlFolder {
        id: row.get(0)?,
        name: row.get(1)?,
        parent_id: row.get(2)?,
        sort_order: row.get(3)?,
    })
}

pub fn list_folders(conn: &Connection) -> AppResult<Vec<SqlFolder>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, parent_id, sort_order FROM sql_categories
         ORDER BY sort_order ASC, name COLLATE NOCASE ASC",
    )?;
    let rows = stmt
        .query_map([], row_to_folder)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn insert_folder(
    conn: &Connection,
    id: &str,
    name: &str,
    parent_id: Option<&str>,
    sort_order: i64,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO sql_categories (id, name, parent_id, sort_order) VALUES (?1, ?2, ?3, ?4)",
        params![id, name, parent_id, sort_order],
    )?;
    Ok(())
}

pub fn rename_folder(conn: &Connection, id: &str, name: &str) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE sql_categories SET name = ?2 WHERE id = ?1",
        params![id, name],
    )?;
    if n == 0 {
        return Err(AppError::not_found("folder not found"));
    }
    Ok(())
}

pub fn delete_folder(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_scripts SET category_id = NULL, updated_at = ?2 WHERE category_id = ?1",
        params![id, now_iso()],
    )?;
    conn.execute(
        "UPDATE sql_categories SET parent_id = NULL WHERE parent_id = ?1",
        [id],
    )?;
    let n = conn.execute("DELETE FROM sql_categories WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found("folder not found"));
    }
    Ok(())
}

pub fn max_folder_sort(conn: &Connection, parent_id: Option<&str>) -> AppResult<i64> {
    let v: i64 = match parent_id {
        Some(pid) => conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM sql_categories WHERE parent_id = ?1",
            [pid],
            |row| row.get(0),
        )?,
        None => conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM sql_categories WHERE parent_id IS NULL",
            [],
            |row| row.get(0),
        )?,
    };
    Ok(v)
}

// Tags
pub fn tags_for_script(conn: &Connection, script_id: &str) -> AppResult<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color, 0
         FROM tag_links l JOIN tags t ON t.id = l.tag_id
         WHERE l.entity_type = 'sql_script' AND l.entity_id = ?1
         ORDER BY t.name COLLATE NOCASE ASC",
    )?;
    let rows = stmt
        .query_map([script_id], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                note_count: 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn tags_for_scripts(conn: &Connection, ids: &[String]) -> AppResult<HashMap<String, Vec<Tag>>> {
    let mut map = HashMap::new();
    if ids.is_empty() {
        return Ok(map);
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        "SELECT l.entity_id, t.id, t.name, t.color
         FROM tag_links l JOIN tags t ON t.id = l.tag_id
         WHERE l.entity_type = 'sql_script' AND l.entity_id IN ({placeholders})"
    );
    let mut stmt = conn.prepare(&sql)?;
    let values: Vec<Value> = ids.iter().map(|id| id.clone().into()).collect();
    let mut rows = stmt.query(params_from_iter(values))?;
    while let Some(row) = rows.next()? {
        let entity_id: String = row.get(0)?;
        let tag = Tag {
            id: row.get(1)?,
            name: row.get(2)?,
            color: row.get(3)?,
            note_count: 0,
        };
        map.entry(entity_id).or_default().push(tag);
    }
    Ok(map)
}

pub fn clear_script_tags(conn: &Connection, script_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM tag_links WHERE entity_type = 'sql_script' AND entity_id = ?1",
        [script_id],
    )?;
    Ok(())
}

pub fn link_script_tag(conn: &Connection, script_id: &str, tag_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO tag_links (tag_id, entity_type, entity_id) VALUES (?1, 'sql_script', ?2)",
        params![tag_id, script_id],
    )?;
    Ok(())
}

// Scripts
pub fn get_script(conn: &Connection, id: &str) -> AppResult<Option<ScriptRow>> {
    let row = conn
        .query_row(
            "SELECT id, title, dialect, db_version, category_id, is_favorite, created_at, updated_at,
                    deleted_at, archived_at, description, file_path, content_hash, body
             FROM sql_scripts WHERE id = ?1",
            [id],
            row_to_script,
        )
        .optional()?;
    Ok(row)
}

pub fn insert_script(conn: &Connection, row: &ScriptRow) -> AppResult<()> {
    let file_path = row.file_path.clone().unwrap_or_default();
    conn.execute(
        "INSERT INTO sql_scripts (
            id, title, dialect, body, category_id, created_at, updated_at,
            file_path, description, db_version, is_favorite, content_hash
         ) VALUES (?1, ?2, ?3, '', ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            row.id,
            row.title,
            row.dialect,
            row.category_id,
            row.created_at,
            row.updated_at,
            file_path,
            row.description,
            row.db_version,
            row.is_favorite as i64,
            row.content_hash,
        ],
    )?;
    Ok(())
}

pub fn update_script_metadata(
    conn: &Connection,
    id: &str,
    title: &str,
    description: &str,
    dialect: &str,
    db_version: Option<&str>,
    content_hash: &str,
    updated_at: &str,
) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE sql_scripts SET title = ?2, description = ?3, dialect = ?4, db_version = ?5,
         content_hash = ?6, updated_at = ?7, body = ''
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, title, description, dialect, db_version, content_hash, updated_at],
    )?;
    if n == 0 {
        return Err(AppError::not_found("script not found"));
    }
    Ok(())
}

pub fn set_file_path(conn: &Connection, id: &str, file_path: &str, hash: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_scripts SET file_path = ?2, content_hash = ?3, body = '' WHERE id = ?1",
        params![id, file_path, hash],
    )?;
    Ok(())
}

pub fn set_favorite(conn: &Connection, id: &str, favorite: bool) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_scripts SET is_favorite = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, favorite as i64, now_iso()],
    )?;
    Ok(())
}

pub fn set_folder(conn: &Connection, id: &str, folder_id: Option<&str>) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_scripts SET category_id = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, folder_id, now_iso()],
    )?;
    Ok(())
}

pub fn set_deleted_at(conn: &Connection, id: &str, deleted_at: Option<&str>) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_scripts SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, deleted_at, now_iso()],
    )?;
    Ok(())
}

pub fn set_archived_at(conn: &Connection, id: &str, archived_at: Option<&str>) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_scripts SET archived_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, archived_at, now_iso()],
    )?;
    Ok(())
}

pub fn hard_delete_script(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM tag_links WHERE entity_type = 'sql_script' AND entity_id = ?1",
        [id],
    )?;
    conn.execute("DELETE FROM sql_script_versions WHERE script_id = ?1", [id])?;
    let n = conn.execute("DELETE FROM sql_scripts WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found("script not found"));
    }
    Ok(())
}

pub fn list_scripts(conn: &Connection, input: &ListScriptsInput) -> AppResult<Vec<ScriptRow>> {
    let mut clauses: Vec<String> = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    if input.trash {
        clauses.push("s.deleted_at IS NOT NULL".into());
    } else if input.archived {
        clauses.push("s.deleted_at IS NULL".into());
        clauses.push("s.archived_at IS NOT NULL".into());
    } else {
        clauses.push("s.deleted_at IS NULL".into());
        clauses.push("s.archived_at IS NULL".into());
    }
    if input.favorites {
        clauses.push("s.is_favorite = 1".into());
    }
    if let Some(fid) = &input.folder_id {
        clauses.push("s.category_id = ?".into());
        values.push(fid.clone().into());
    } else if input.unfiled {
        clauses.push("s.category_id IS NULL".into());
    }
    if let Some(dialect) = &input.dialect {
        clauses.push("s.dialect = ?".into());
        values.push(dialect.clone().into());
    }
    if let Some(tag_id) = &input.tag_id {
        clauses.push(
            "s.id IN (SELECT entity_id FROM tag_links WHERE entity_type = 'sql_script' AND tag_id = ?)"
                .into(),
        );
        values.push(tag_id.clone().into());
    }

    let where_sql = clauses.join(" AND ");
    let sql = format!(
        "SELECT {SCRIPT_COLS}, s.body FROM sql_scripts s WHERE {where_sql}
         ORDER BY s.is_favorite DESC, s.updated_at DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(params_from_iter(values), row_to_script)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

// FTS
pub fn fts_upsert(
    conn: &Connection,
    script_id: &str,
    title: &str,
    description: &str,
    body: &str,
) -> AppResult<()> {
    conn.execute("DELETE FROM sql_scripts_fts WHERE script_id = ?1", [script_id])?;
    conn.execute(
        "INSERT INTO sql_scripts_fts (script_id, title, description, body) VALUES (?1, ?2, ?3, ?4)",
        params![script_id, title, description, body],
    )?;
    Ok(())
}

pub fn fts_delete(conn: &Connection, script_id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM sql_scripts_fts WHERE script_id = ?1", [script_id])?;
    Ok(())
}

pub fn build_fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = raw
        .split_whitespace()
        .filter_map(|token| {
            let cleaned: String = token
                .chars()
                .filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
                .collect();
            let cleaned = cleaned.trim_matches('-');
            if cleaned.is_empty() {
                None
            } else {
                Some(format!("\"{}\"*", cleaned.replace('"', "\"\"")))
            }
        })
        .collect();
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" AND "))
    }
}

pub fn search_scripts(conn: &Connection, fts_query: &str, limit: i64) -> AppResult<Vec<SearchHit>> {
    let sql = "SELECT sql_scripts_fts.script_id, s.title,
                      snippet(sql_scripts_fts, 3, char(1), char(2), '…', 20)
               FROM sql_scripts_fts JOIN sql_scripts s ON s.id = sql_scripts_fts.script_id
               WHERE sql_scripts_fts MATCH ?1 AND s.deleted_at IS NULL
               ORDER BY bm25(sql_scripts_fts), s.updated_at DESC
               LIMIT ?2";
    let mut stmt = conn.prepare(sql)?;
    let hits = stmt
        .query_map(params![fts_query, limit], |row| {
            Ok(SearchHit {
                script_id: row.get(0)?,
                title: row.get(1)?,
                snippet: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(hits)
}

pub fn count_active_scripts(conn: &Connection) -> AppResult<i64> {
    let c: i64 = conn.query_row(
        "SELECT COUNT(1) FROM sql_scripts WHERE deleted_at IS NULL AND archived_at IS NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(c)
}

pub fn count_fts_rows(conn: &Connection) -> AppResult<i64> {
    let c: i64 = conn
        .query_row("SELECT COUNT(1) FROM sql_scripts_fts", [], |row| row.get(0))
        .unwrap_or(0);
    Ok(c)
}

const MAX_SCRIPT_VERSIONS: i64 = 50;

pub fn insert_script_version(
    conn: &Connection,
    id: &str,
    script_id: &str,
    title: &str,
    description: &str,
    dialect: &str,
    db_version: Option<&str>,
    body: &str,
    content_hash: &str,
    created_at: &str,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO sql_script_versions (
            id, script_id, body, created_at, title, description, dialect, db_version, content_hash
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            script_id,
            body,
            created_at,
            title,
            description,
            dialect,
            db_version,
            content_hash
        ],
    )?;
    prune_script_versions(conn, script_id)?;
    Ok(())
}

fn prune_script_versions(conn: &Connection, script_id: &str) -> AppResult<()> {
    let excess: i64 = conn.query_row(
        "SELECT COUNT(1) - ?2 FROM sql_script_versions WHERE script_id = ?1",
        params![script_id, MAX_SCRIPT_VERSIONS],
        |row| row.get(0),
    )?;
    if excess <= 0 {
        return Ok(());
    }
    conn.execute(
        "DELETE FROM sql_script_versions WHERE id IN (
            SELECT id FROM sql_script_versions WHERE script_id = ?1
            ORDER BY created_at ASC LIMIT ?2
         )",
        params![script_id, excess],
    )?;
    Ok(())
}

pub fn list_script_versions(
    conn: &Connection,
    script_id: &str,
    limit: i64,
) -> AppResult<Vec<ScriptVersionSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, script_id, title, dialect, content_hash, created_at
         FROM sql_script_versions WHERE script_id = ?1
         ORDER BY created_at DESC LIMIT ?2",
    )?;
    let rows = stmt
        .query_map(params![script_id, limit], |row| {
            Ok(ScriptVersionSummary {
                id: row.get(0)?,
                script_id: row.get(1)?,
                title: row.get(2)?,
                dialect: row.get(3)?,
                content_hash: row.get(4)?,
                created_at: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn get_script_version(conn: &Connection, id: &str) -> AppResult<Option<ScriptVersionDetail>> {
    let mut stmt = conn.prepare(
        "SELECT id, script_id, title, description, dialect, db_version, body, content_hash, created_at
         FROM sql_script_versions WHERE id = ?1",
    )?;
    let row = stmt
        .query_row([id], |row| {
            Ok(ScriptVersionDetail {
                id: row.get(0)?,
                script_id: row.get(1)?,
                title: row.get(2)?,
                description: row.get(3)?,
                dialect: row.get(4)?,
                db_version: row.get(5)?,
                body: row.get(6)?,
                content_hash: row.get(7)?,
                created_at: row.get(8)?,
            })
        })
        .optional()?;
    Ok(row)
}

pub fn list_linked_notes(conn: &Connection, script_id: &str) -> AppResult<Vec<LinkedNoteSummary>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title FROM sql_script_notes sn
         INNER JOIN notes n ON n.id = sn.note_id
         WHERE sn.script_id = ?1 AND n.deleted_at IS NULL
         ORDER BY n.title ASC",
    )?;
    let rows = stmt
        .query_map([script_id], |row| {
            Ok(LinkedNoteSummary {
                id: row.get(0)?,
                title: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn list_linked_tasks(conn: &Connection, script_id: &str) -> AppResult<Vec<LinkedTaskSummary>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, t.status FROM sql_script_tasks st
         INNER JOIN tasks t ON t.id = st.task_id
         WHERE st.script_id = ?1 AND t.deleted_at IS NULL
         ORDER BY t.title ASC",
    )?;
    let rows = stmt
        .query_map([script_id], |row| {
            Ok(LinkedTaskSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                status: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn link_script_note(conn: &Connection, script_id: &str, note_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO sql_script_notes (script_id, note_id, created_at) VALUES (?1, ?2, ?3)",
        params![script_id, note_id, now_iso()],
    )?;
    Ok(())
}

pub fn unlink_script_note(conn: &Connection, script_id: &str, note_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM sql_script_notes WHERE script_id = ?1 AND note_id = ?2",
        params![script_id, note_id],
    )?;
    Ok(())
}

pub fn link_script_task(conn: &Connection, script_id: &str, task_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO sql_script_tasks (script_id, task_id, created_at) VALUES (?1, ?2, ?3)",
        params![script_id, task_id, now_iso()],
    )?;
    Ok(())
}

pub fn unlink_script_task(conn: &Connection, script_id: &str, task_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM sql_script_tasks WHERE script_id = ?1 AND task_id = ?2",
        params![script_id, task_id],
    )?;
    Ok(())
}

pub fn list_sql_templates(conn: &Connection) -> AppResult<Vec<SqlTemplate>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, description, body_template, dialect, db_version, is_system, sort_order, created_at, updated_at
         FROM sql_templates WHERE deleted_at IS NULL
         ORDER BY sort_order ASC, name ASC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(SqlTemplate {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                body_template: row.get(3)?,
                dialect: row.get(4)?,
                db_version: row.get(5)?,
                is_system: row.get::<_, i64>(6)? != 0,
                sort_order: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn insert_sql_template(
    conn: &Connection,
    id: &str,
    name: &str,
    description: &str,
    body_template: &str,
    dialect: &str,
    db_version: Option<&str>,
    is_system: bool,
    sort_order: i64,
) -> AppResult<SqlTemplate> {
    let ts = now_iso();
    conn.execute(
        "INSERT INTO sql_templates (
            id, name, description, body_template, dialect, db_version, is_system, sort_order, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            name,
            description,
            body_template,
            dialect,
            db_version,
            is_system as i64,
            sort_order,
            ts,
            ts
        ],
    )?;
    list_sql_templates(conn)?
        .into_iter()
        .find(|t| t.id == id)
        .ok_or_else(|| AppError::msg("template insert failed"))
}

pub fn get_sql_template(conn: &Connection, id: &str) -> AppResult<SqlTemplate> {
    let mut stmt = conn.prepare(
        "SELECT id, name, description, body_template, dialect, db_version, is_system, sort_order, created_at, updated_at
         FROM sql_templates WHERE id = ?1 AND deleted_at IS NULL",
    )?;
    stmt.query_row([id], |row| {
        Ok(SqlTemplate {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            body_template: row.get(3)?,
            dialect: row.get(4)?,
            db_version: row.get(5)?,
            is_system: row.get::<_, i64>(6)? != 0,
            sort_order: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
        })
    })
    .map_err(|_| AppError::not_found("template not found"))
}

pub fn update_sql_template(
    conn: &Connection,
    id: &str,
    name: &str,
    description: &str,
    body_template: &str,
    dialect: &str,
    db_version: Option<&str>,
) -> AppResult<()> {
    conn.execute(
        "UPDATE sql_templates SET name = ?2, description = ?3, body_template = ?4,
         dialect = ?5, db_version = ?6, updated_at = ?7 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, name, description, body_template, dialect, db_version, now_iso()],
    )?;
    Ok(())
}

pub fn delete_sql_template(conn: &Connection, id: &str) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE sql_templates SET deleted_at = ?2 WHERE id = ?1 AND is_system = 0",
        params![id, now_iso()],
    )?;
    if n == 0 {
        return Err(AppError::validation("system template cannot be deleted"));
    }
    Ok(())
}

pub fn sql_template_count(conn: &Connection) -> AppResult<i64> {
    let c: i64 = conn.query_row(
        "SELECT COUNT(1) FROM sql_templates WHERE deleted_at IS NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(c)
}

pub fn list_archive_reports(conn: &Connection, limit: i64) -> AppResult<Vec<SqlArchiveDailyReport>> {
    let mut stmt = conn.prepare(
        "SELECT id, archive_date, script_count, created_at
         FROM sql_archive_daily_reports ORDER BY archive_date DESC LIMIT ?1",
    )?;
    let rows = stmt
        .query_map([limit], |row| {
            Ok(SqlArchiveDailyReport {
                id: row.get(0)?,
                archive_date: row.get(1)?,
                script_count: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn upsert_archive_report(
    conn: &Connection,
    id: &str,
    archive_date: &str,
    script_count: i64,
) -> AppResult<SqlArchiveDailyReport> {
    let ts = now_iso();
    conn.execute(
        "INSERT INTO sql_archive_daily_reports (id, archive_date, script_count, created_at)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(archive_date) DO UPDATE SET script_count = excluded.script_count, created_at = excluded.created_at",
        params![id, archive_date, script_count, ts],
    )?;
    let mut stmt = conn.prepare(
        "SELECT id, archive_date, script_count, created_at FROM sql_archive_daily_reports WHERE archive_date = ?1",
    )?;
    stmt.query_row([archive_date], |row| {
        Ok(SqlArchiveDailyReport {
            id: row.get(0)?,
            archive_date: row.get(1)?,
            script_count: row.get(2)?,
            created_at: row.get(3)?,
        })
    })
    .map_err(AppError::from)
}

pub fn list_scripts_for_daily_archive(
    conn: &Connection,
    client_local_date: &str,
) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT id FROM sql_scripts
         WHERE deleted_at IS NULL AND archived_at IS NULL
           AND date(updated_at) = date(?1)",
    )?;
    let ids = stmt
        .query_map([client_local_date], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ids)
}

pub fn count_archived_scripts(conn: &Connection) -> AppResult<i64> {
    let c: i64 = conn.query_row(
        "SELECT COUNT(1) FROM sql_scripts WHERE deleted_at IS NULL AND archived_at IS NOT NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(c)
}

pub fn count_favorite_scripts(conn: &Connection) -> AppResult<i64> {
    let c: i64 = conn.query_row(
        "SELECT COUNT(1) FROM sql_scripts WHERE deleted_at IS NULL AND archived_at IS NULL AND is_favorite = 1",
        [],
        |row| row.get(0),
    )?;
    Ok(c)
}

pub fn list_recent_scripts(conn: &Connection, limit: i64) -> AppResult<Vec<ScriptRow>> {
    let sql = format!(
        "SELECT {SCRIPT_COLS}, s.body FROM sql_scripts s
         WHERE s.deleted_at IS NULL AND s.archived_at IS NULL
         ORDER BY s.updated_at DESC LIMIT ?1"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map([limit], row_to_script)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn dialect_counts(conn: &Connection) -> AppResult<Vec<(String, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT dialect, COUNT(1) FROM sql_scripts
         WHERE deleted_at IS NULL AND archived_at IS NULL
         GROUP BY dialect ORDER BY COUNT(1) DESC",
    )?;
    let rows = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}