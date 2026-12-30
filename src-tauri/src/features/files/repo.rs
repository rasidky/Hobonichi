use chrono::{SecondsFormat, Utc};
use rusqlite::{params, Connection, Row};
use std::collections::HashMap;

use crate::core::error::{AppError, AppResult};
use crate::features::files::models::{FileFolder, FileSummary, ListFilesInput, SearchHit};
use crate::features::notes::models::Tag;
use crate::features::notes::repo::{build_fts_query, list_tags};

const FILE_COLS: &str = "f.id, f.display_name, f.original_filename, f.file_extension, f.mime_type, \
    f.size_bytes, f.storage_mode, f.category_id, f.project_id, f.is_favorite, f.is_pinned, \
    f.created_at, f.updated_at, f.imported_at, f.archive_date, f.reporting_date, f.description, \
    f.ref_status, f.content_hash, f.stored_path, f.deleted_at";

#[derive(Debug, Clone)]
pub struct FileRow {
    pub id: String,
    pub display_name: String,
    pub original_filename: String,
    pub file_extension: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub storage_mode: String,
    pub category_id: Option<String>,
    pub project_id: Option<String>,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    pub imported_at: Option<String>,
    pub archive_date: Option<String>,
    pub reporting_date: Option<String>,
    pub description: String,
    pub ref_status: Option<String>,
    pub content_hash: String,
    pub stored_path: String,
    pub deleted_at: Option<String>,
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn row_to_file(row: &Row<'_>) -> rusqlite::Result<FileRow> {
    Ok(FileRow {
        id: row.get(0)?,
        display_name: row.get(1)?,
        original_filename: row.get(2)?,
        file_extension: row.get(3)?,
        mime_type: row.get(4)?,
        size_bytes: row.get(5)?,
        storage_mode: row.get(6)?,
        category_id: row.get(7)?,
        project_id: row.get(8)?,
        is_favorite: row.get::<_, i64>(9)? != 0,
        is_pinned: row.get::<_, i64>(10)? != 0,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
        imported_at: row.get(13)?,
        archive_date: row.get(14)?,
        reporting_date: row.get(15)?,
        description: row.get(16)?,
        ref_status: row.get(17)?,
        content_hash: row.get(18)?,
        stored_path: row.get(19)?,
        deleted_at: row.get(20)?,
    })
}

pub fn to_summary(row: &FileRow, tags: Vec<Tag>) -> FileSummary {
    FileSummary {
        id: row.id.clone(),
        display_name: row.display_name.clone(),
        original_filename: row.original_filename.clone(),
        file_extension: row.file_extension.clone(),
        mime_type: row.mime_type.clone(),
        size_bytes: row.size_bytes,
        storage_mode: row.storage_mode.clone(),
        folder_id: row.category_id.clone(),
        project_id: row.project_id.clone(),
        is_favorite: row.is_favorite,
        is_pinned: row.is_pinned,
        created_at: row.created_at.clone(),
        updated_at: row.updated_at.clone(),
        imported_at: row.imported_at.clone(),
        archive_date: row.archive_date.clone(),
        reporting_date: row.reporting_date.clone(),
        description: row.description.clone(),
        ref_status: row.ref_status.clone(),
        content_hash: row.content_hash.clone(),
        tags,
    }
}

pub fn tags_for_files(conn: &Connection, ids: &[String]) -> AppResult<HashMap<String, Vec<Tag>>> {
    let mut map: HashMap<String, Vec<Tag>> = HashMap::new();
    if ids.is_empty() {
        return Ok(map);
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT l.entity_id, t.id, t.name, t.color
         FROM tag_links l JOIN tags t ON t.id = l.tag_id
         WHERE l.entity_type = 'file' AND l.entity_id IN ({placeholders})"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut values: Vec<rusqlite::types::Value> = ids.iter().map(|id| id.clone().into()).collect();
    let rows = stmt.query_map(rusqlite::params_from_iter(values.drain(..)), |row| {
        Ok((
            row.get::<_, String>(0)?,
            Tag {
                id: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                note_count: 0,
            },
        ))
    })?;
    for r in rows {
        let (entity_id, tag) = r?;
        map.entry(entity_id).or_default().push(tag);
    }
    Ok(map)
}

pub fn get_file(conn: &Connection, id: &str) -> AppResult<FileRow> {
    let sql = format!("SELECT {FILE_COLS} FROM files f WHERE f.id = ?1");
    conn.query_row(&sql, [id], row_to_file)
        .map_err(|_| AppError::not_found(format!("file '{id}' not found")))
}

pub fn find_by_hash(conn: &Connection, hash: &str) -> AppResult<Option<FileRow>> {
    let sql = format!(
        "SELECT {FILE_COLS} FROM files f
         WHERE f.content_hash = ?1 AND f.deleted_at IS NULL ORDER BY f.imported_at DESC LIMIT 1"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query_map([hash], row_to_file)?;
    if let Some(row) = rows.next() {
        Ok(Some(row?))
    } else {
        Ok(None)
    }
}

pub fn insert_file(conn: &Connection, row: &FileRow) -> AppResult<()> {
    conn.execute(
        "INSERT INTO files (
            id, display_name, original_filename, file_extension, stored_path, mime_type, size_bytes,
            storage_mode, category_id, project_id, is_favorite, is_pinned, created_at, updated_at,
            imported_at, archive_date, reporting_date, description, ref_status, content_hash, sort_order
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,0)",
        params![
            row.id,
            row.display_name,
            row.original_filename,
            row.file_extension,
            row.stored_path,
            row.mime_type,
            row.size_bytes,
            row.storage_mode,
            row.category_id,
            row.project_id,
            row.is_favorite as i64,
            row.is_pinned as i64,
            row.created_at,
            row.updated_at,
            row.imported_at,
            row.archive_date,
            row.reporting_date,
            row.description,
            row.ref_status,
            row.content_hash,
        ],
    )?;
    Ok(())
}

pub fn update_metadata(
    conn: &Connection,
    id: &str,
    display_name: &str,
    description: &str,
    category_id: Option<&str>,
    project_id: Option<&str>,
    archive_date: Option<&str>,
    reporting_date: Option<&str>,
    sort_order: Option<i64>,
    updated_at: &str,
) -> AppResult<()> {
    let sort = sort_order.unwrap_or_else(|| {
        conn.query_row(
            "SELECT sort_order FROM files WHERE id = ?1",
            [id],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
    });
    let n = conn.execute(
        "UPDATE files SET display_name = ?2, description = ?3, category_id = ?4, project_id = ?5,
         archive_date = ?6, reporting_date = ?7, sort_order = ?8, updated_at = ?9 WHERE id = ?1",
        params![
            id,
            display_name,
            description,
            category_id,
            project_id,
            archive_date,
            reporting_date,
            sort,
            updated_at,
        ],
    )?;
    if n == 0 {
        return Err(AppError::not_found(format!("file '{id}' not found")));
    }
    Ok(())
}

pub fn set_stored_path(conn: &Connection, id: &str, stored_path: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE files SET stored_path = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, stored_path, now_iso()],
    )?;
    Ok(())
}

pub fn set_ref_status(conn: &Connection, id: &str, status: Option<&str>) -> AppResult<()> {
    conn.execute(
        "UPDATE files SET ref_status = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, status, now_iso()],
    )?;
    Ok(())
}

pub fn set_deleted_at(conn: &Connection, id: &str, deleted_at: Option<&str>) -> AppResult<()> {
    conn.execute(
        "UPDATE files SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, deleted_at, now_iso()],
    )?;
    Ok(())
}

pub fn delete_file_row(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM tag_links WHERE entity_type = 'file' AND entity_id = ?1", [id])?;
    let n = conn.execute("DELETE FROM files WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found(format!("file '{id}' not found")));
    }
    fts_delete(conn, id)?;
    Ok(())
}

pub fn set_flags(
    conn: &Connection,
    id: &str,
    is_favorite: bool,
    is_pinned: bool,
) -> AppResult<()> {
    conn.execute(
        "UPDATE files SET is_favorite = ?2, is_pinned = ?3, updated_at = ?4 WHERE id = ?1",
        params![id, is_favorite as i64, is_pinned as i64, now_iso()],
    )?;
    Ok(())
}

pub fn list_files(conn: &Connection, input: ListFilesInput) -> AppResult<Vec<FileRow>> {
    let mut clauses = Vec::new();
    let mut values: Vec<rusqlite::types::Value> = Vec::new();

    if input.trash {
        clauses.push("f.deleted_at IS NOT NULL");
    } else {
        clauses.push("f.deleted_at IS NULL");
    }
    if input.favorites {
        clauses.push("f.is_favorite = 1");
    }
    if input.pinned {
        clauses.push("f.is_pinned = 1");
    }
    if input.unfiled {
        clauses.push("f.category_id IS NULL");
    } else if let Some(folder) = input.folder_id {
        clauses.push("f.category_id = ?");
        values.push(folder.into());
    }
    if let Some(tag) = input.tag_id {
        clauses.push(
            "f.id IN (SELECT entity_id FROM tag_links WHERE entity_type = 'file' AND tag_id = ?)",
        );
        values.push(tag.into());
    }
    if let Some(project) = input.project_id {
        clauses.push("f.project_id = ?");
        values.push(project.into());
    }
    if let Some(ext) = input.extension {
        let norm = ext.trim_start_matches('.').to_ascii_lowercase();
        clauses.push("LOWER(f.file_extension) = ?");
        values.push(format!(".{norm}").into());
    }
    if let Some(archive) = input.archive_date {
        clauses.push("f.archive_date = ?");
        values.push(archive.into());
    }
    if let Some(from) = input.archive_from {
        clauses.push("f.archive_date >= ?");
        values.push(from.into());
    }
    if let Some(to) = input.archive_to {
        clauses.push("f.archive_date <= ?");
        values.push(to.into());
    }
    if let Some(mode) = input.storage_mode {
        clauses.push("f.storage_mode = ?");
        values.push(mode.into());
    }

    let where_sql = clauses.join(" AND ");
    let sql = format!(
        "SELECT {FILE_COLS} FROM files f WHERE {where_sql}
         ORDER BY f.is_pinned DESC, f.updated_at DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(values), row_to_file)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn set_file_tags(conn: &Connection, file_id: &str, tag_ids: &[String]) -> AppResult<()> {
    conn.execute(
        "DELETE FROM tag_links WHERE entity_type = 'file' AND entity_id = ?1",
        [file_id],
    )?;
    for tag_id in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO tag_links (tag_id, entity_type, entity_id) VALUES (?1, 'file', ?2)",
            params![tag_id, file_id],
        )?;
    }
    Ok(())
}

// Folders (file_categories)
pub fn list_folders(conn: &Connection) -> AppResult<Vec<FileFolder>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, parent_id, sort_order FROM file_categories ORDER BY sort_order, name",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(FileFolder {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                sort_order: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn insert_folder(conn: &Connection, folder: &FileFolder) -> AppResult<()> {
    conn.execute(
        "INSERT INTO file_categories (id, name, parent_id, sort_order) VALUES (?1,?2,?3,?4)",
        params![
            folder.id,
            folder.name,
            folder.parent_id,
            folder.sort_order
        ],
    )?;
    Ok(())
}

pub fn rename_folder(conn: &Connection, id: &str, name: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE file_categories SET name = ?2 WHERE id = ?1",
        params![id, name],
    )?;
    Ok(())
}

pub fn delete_folder(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE files SET category_id = NULL WHERE category_id = ?1",
        [id],
    )?;
    conn.execute(
        "UPDATE file_categories SET parent_id = (
            SELECT parent_id FROM file_categories WHERE id = ?1
        ) WHERE parent_id = ?1",
        [id],
    )?;
    conn.execute("DELETE FROM file_categories WHERE id = ?1", [id])?;
    Ok(())
}

// FTS
pub fn fts_upsert(
    conn: &Connection,
    file_id: &str,
    display_name: &str,
    original_filename: &str,
    description: &str,
) -> AppResult<()> {
    conn.execute("DELETE FROM files_fts WHERE file_id = ?1", [file_id])?;
    conn.execute(
        "INSERT INTO files_fts (file_id, display_name, original_filename, description)
         VALUES (?1, ?2, ?3, ?4)",
        params![file_id, display_name, original_filename, description],
    )?;
    Ok(())
}

pub fn fts_delete(conn: &Connection, file_id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM files_fts WHERE file_id = ?1", [file_id])?;
    Ok(())
}

pub fn search_files(conn: &Connection, raw_query: &str, limit: i64) -> AppResult<Vec<SearchHit>> {
    let Some(fts_query) = build_fts_query(raw_query) else {
        return Ok(Vec::new());
    };
    let sql = "SELECT files_fts.file_id, f.display_name,
                      snippet(files_fts, 2, char(1), char(2), '…', 20)
               FROM files_fts JOIN files f ON f.id = files_fts.file_id
               WHERE files_fts MATCH ?1 AND f.deleted_at IS NULL
               ORDER BY bm25(files_fts), f.updated_at DESC LIMIT ?2";
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(params![fts_query, limit], |row| {
        Ok(SearchHit {
            file_id: row.get(0)?,
            title: row.get(1)?,
            snippet: row.get(2)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(AppError::from)
}

pub fn reindex_all(conn: &Connection) -> AppResult<()> {
    conn.execute("DELETE FROM files_fts", [])?;
    let mut stmt = conn.prepare(
        "SELECT id, display_name, original_filename, description FROM files WHERE deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })?;
    for r in rows {
        let (id, dn, orig, desc) = r?;
        fts_upsert(conn, &id, &dn, &orig, &desc)?;
    }
    Ok(())
}

pub fn sync_fts_if_needed(conn: &Connection) -> AppResult<()> {
    let file_count: i64 = conn.query_row(
        "SELECT COUNT(1) FROM files WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    let fts_count: i64 = conn
        .query_row("SELECT COUNT(1) FROM files_fts", [], |r| r.get(0))
        .unwrap_or(0);
    if file_count != fts_count {
        reindex_all(conn)?;
    }
    Ok(())
}

/// Refreshes tag note_count fields after file tag changes (reuses list_tags side effect).
pub fn refresh_tag_counts(conn: &Connection) -> AppResult<()> {
    let _ = list_tags(conn)?;
    Ok(())
}

pub fn list_linked_notes(
    conn: &Connection,
    file_id: &str,
) -> AppResult<Vec<crate::features::files::models::FileLinkedNote>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title FROM file_notes fn
         INNER JOIN notes n ON n.id = fn.note_id
         WHERE fn.file_id = ?1 AND n.deleted_at IS NULL
         ORDER BY n.title COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([file_id], |row| {
        Ok(crate::features::files::models::FileLinkedNote {
            id: row.get(0)?,
            title: row.get(1)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}

pub fn list_linked_tasks(
    conn: &Connection,
    file_id: &str,
) -> AppResult<Vec<crate::features::files::models::FileLinkedTask>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.title, t.status FROM file_tasks ft
         INNER JOIN tasks t ON t.id = ft.task_id
         WHERE ft.file_id = ?1 AND t.deleted_at IS NULL
         ORDER BY t.title COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([file_id], |row| {
        Ok(crate::features::files::models::FileLinkedTask {
            id: row.get(0)?,
            title: row.get(1)?,
            status: row.get(2)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}

pub fn list_linked_scripts(
    conn: &Connection,
    file_id: &str,
) -> AppResult<Vec<crate::features::files::models::FileLinkedScript>> {
    let mut stmt = conn.prepare(
        "SELECT s.id, s.title, s.dialect FROM file_sql_scripts fs
         INNER JOIN sql_scripts s ON s.id = fs.script_id
         WHERE fs.file_id = ?1 AND s.deleted_at IS NULL
         ORDER BY s.title COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([file_id], |row| {
        Ok(crate::features::files::models::FileLinkedScript {
            id: row.get(0)?,
            title: row.get(1)?,
            dialect: row.get(2)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}

pub fn link_file_note(conn: &Connection, file_id: &str, note_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO file_notes (file_id, note_id) VALUES (?1, ?2)",
        params![file_id, note_id],
    )?;
    Ok(())
}

pub fn unlink_file_note(conn: &Connection, file_id: &str, note_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM file_notes WHERE file_id = ?1 AND note_id = ?2",
        params![file_id, note_id],
    )?;
    Ok(())
}

pub fn link_file_task(conn: &Connection, file_id: &str, task_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO file_tasks (file_id, task_id) VALUES (?1, ?2)",
        params![file_id, task_id],
    )?;
    Ok(())
}

pub fn unlink_file_task(conn: &Connection, file_id: &str, task_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM file_tasks WHERE file_id = ?1 AND task_id = ?2",
        params![file_id, task_id],
    )?;
    Ok(())
}

pub fn link_file_script(conn: &Connection, file_id: &str, script_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO file_sql_scripts (file_id, script_id) VALUES (?1, ?2)",
        params![file_id, script_id],
    )?;
    Ok(())
}

pub fn unlink_file_script(conn: &Connection, file_id: &str, script_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM file_sql_scripts WHERE file_id = ?1 AND script_id = ?2",
        params![file_id, script_id],
    )?;
    Ok(())
}

pub fn count_active_files(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM files WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn count_favorite_files(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM files WHERE deleted_at IS NULL AND is_favorite = 1",
        [],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn count_trash_files(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM files WHERE deleted_at IS NOT NULL",
        [],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn count_broken_refs(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM files WHERE deleted_at IS NULL AND storage_mode = 'referenced'
         AND ref_status IS NOT NULL AND ref_status != 'ok'",
        [],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn sum_managed_bytes(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COALESCE(SUM(size_bytes), 0) FROM files
         WHERE deleted_at IS NULL AND storage_mode = 'managed'",
        [],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn list_recent_files(conn: &Connection, limit: i64) -> AppResult<Vec<FileRow>> {
    let sql = format!(
        "SELECT {FILE_COLS} FROM files f
         WHERE f.deleted_at IS NULL
         ORDER BY f.updated_at DESC
         LIMIT ?1"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([limit], row_to_file)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}

pub fn extension_counts(conn: &Connection, limit: i64) -> AppResult<Vec<(String, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT LOWER(COALESCE(NULLIF(file_extension, ''), '(none)')) AS ext, COUNT(1) AS cnt
         FROM files WHERE deleted_at IS NULL
         GROUP BY ext
         ORDER BY cnt DESC, ext ASC
         LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}