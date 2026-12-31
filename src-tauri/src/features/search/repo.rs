use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};

use crate::core::error::AppResult;
use crate::features::notes::repo::build_fts_query;
use crate::features::search::filters::GlobalSearchFilters;
use crate::features::search::models::GlobalSearchHit;

const SCHEMA_VERSION: i32 = 2;

pub fn set_index_state(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO search_index_state (key, value, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        params![key, value, now],
    )?;
    Ok(())
}

pub fn get_index_state(conn: &Connection, key: &str) -> AppResult<Option<String>> {
    let mut stmt = conn.prepare("SELECT value FROM search_index_state WHERE key = ?1")?;
    let mut rows = stmt.query([key])?;
    if let Some(row) = rows.next()? {
        Ok(Some(row.get(0)?))
    } else {
        Ok(None)
    }
}

fn wants(types: &[String], kind: &str) -> bool {
    types.is_empty() || types.iter().any(|t| t == kind)
}

fn tag_filter_sql(alias: &str, entity: &str, tag_id: Option<&str>) -> (String, bool) {
    match tag_id {
        Some(_) => (
            format!(
                " AND {alias}.id IN (SELECT entity_id FROM tag_links WHERE entity_type = '{entity}' AND tag_id = ?)"
            ),
            true,
        ),
        None => (String::new(), false),
    }
}

fn date_range_sql(alias: &str, after: Option<&str>, before: Option<&str>) -> String {
    let mut s = String::new();
    if after.is_some() {
        s.push_str(&format!(" AND date({alias}.updated_at) >= date(?)"));
    }
    if before.is_some() {
        s.push_str(&format!(" AND date({alias}.updated_at) <= date(?)"));
    }
    s
}

fn favorite_sql(alias: &str, column: &str, favorites_only: bool) -> String {
    if favorites_only {
        format!(" AND COALESCE({alias}.{column}, 0) = 1")
    } else {
        String::new()
    }
}

pub fn search_notes(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    include_trash: bool,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "note") {
        return Ok(vec![]);
    }
    let deleted = if include_trash {
        ""
    } else {
        " AND n.deleted_at IS NULL"
    };
    let (tag_sql, has_tag) = tag_filter_sql("n", "note", filters.tag_id.as_deref());
    let fav = favorite_sql("n", "is_favorite", filters.favorites_only);
    let dates = date_range_sql("n", filters.after.as_deref(), filters.before.as_deref());
    let sql = format!(
        "SELECT n.id, n.title,
                snippet(notes_fts, 2, char(1), char(2), '…', 20),
                COALESCE(f.name, 'Notes'),
                n.updated_at, bm25(notes_fts), COALESCE(n.is_favorite, 0), 0
         FROM notes_fts
         JOIN notes n ON n.id = notes_fts.note_id
         LEFT JOIN note_folders f ON f.id = n.folder_id
         WHERE notes_fts MATCH ?1{deleted}{tag_sql}{fav}{dates}
         ORDER BY bm25(notes_fts), n.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if has_tag {
        bind.push(Box::new(filters.tag_id.clone().unwrap()));
    }
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), map_hit("note"))?;
    collect(rows)
}

pub fn search_sql(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    include_trash: bool,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "sql") {
        return Ok(vec![]);
    }
    let deleted = if include_trash {
        ""
    } else {
        " AND s.deleted_at IS NULL"
    };
    let (tag_sql, has_tag) = tag_filter_sql("s", "sql_script", filters.tag_id.as_deref());
    let fav = favorite_sql("s", "is_favorite", filters.favorites_only);
    let dates = date_range_sql("s", filters.after.as_deref(), filters.before.as_deref());
    let dialect = if filters.sql_dialect.is_some() {
        " AND lower(s.dialect) = lower(?)"
    } else {
        ""
    };
    let sql = format!(
        "SELECT s.id, s.title,
                snippet(sql_scripts_fts, 3, char(1), char(2), '…', 20),
                COALESCE(c.name, 'SQL'),
                s.updated_at, bm25(sql_scripts_fts), COALESCE(s.is_favorite, 0), 0
         FROM sql_scripts_fts
         JOIN sql_scripts s ON s.id = sql_scripts_fts.script_id
         LEFT JOIN sql_categories c ON c.id = s.folder_id
         WHERE sql_scripts_fts MATCH ?1{deleted}{tag_sql}{fav}{dates}{dialect}
         ORDER BY bm25(sql_scripts_fts), s.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if has_tag {
        bind.push(Box::new(filters.tag_id.clone().unwrap()));
    }
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    if let Some(d) = &filters.sql_dialect {
        bind.push(Box::new(d.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), map_hit("sql"))?;
    collect(rows)
}

pub fn search_files(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    include_trash: bool,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "file") {
        return Ok(vec![]);
    }
    let deleted = if include_trash {
        ""
    } else {
        " AND f.deleted_at IS NULL"
    };
    let (tag_sql, has_tag) = tag_filter_sql("f", "file", filters.tag_id.as_deref());
    let fav = favorite_sql("f", "is_favorite", filters.favorites_only);
    let dates = date_range_sql("f", filters.after.as_deref(), filters.before.as_deref());
    let project_sql = if filters.project_id.is_some() {
        " AND f.project_id = ?"
    } else {
        ""
    };
    let ext_sql = if filters.file_ext.is_some() {
        " AND lower(f.file_extension) = lower(?)"
    } else {
        ""
    };
    let sql = format!(
        "SELECT f.id, f.display_name,
                snippet(files_fts, 2, char(1), char(2), '…', 20),
                COALESCE(cat.name, 'Files'),
                f.updated_at, bm25(files_fts), COALESCE(f.is_favorite, 0), 0
         FROM files_fts
         JOIN files f ON f.id = files_fts.file_id
         LEFT JOIN file_categories cat ON cat.id = f.category_id
         WHERE files_fts MATCH ?1{deleted}{tag_sql}{fav}{dates}{project_sql}{ext_sql}
         ORDER BY bm25(files_fts), f.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if has_tag {
        bind.push(Box::new(filters.tag_id.clone().unwrap()));
    }
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    if let Some(pid) = &filters.project_id {
        bind.push(Box::new(pid.clone()));
    }
    if let Some(ext) = &filters.file_ext {
        bind.push(Box::new(ext.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), map_hit("file"))?;
    collect(rows)
}

pub fn search_journal(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "journal") {
        return Ok(vec![]);
    }
    let fav = favorite_sql("j", "is_favorite", filters.favorites_only);
    let dates = date_range_sql("j", filters.after.as_deref(), filters.before.as_deref());
    let sql = format!(
        "SELECT j.id, j.title,
                snippet(journal_entries_fts, 1, char(1), char(2), '…', 16),
                j.entry_date, j.updated_at, bm25(journal_entries_fts), COALESCE(j.is_favorite, 0), 0
         FROM journal_entries_fts f
         JOIN journal_entries j ON j.id = f.entry_id
         WHERE journal_entries_fts MATCH ?1 AND j.deleted_at IS NULL{fav}{dates}
         ORDER BY bm25(journal_entries_fts), j.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), |row| {
        let entry_date: String = row.get(3)?;
        let bm25: f64 = row.get(5)?;
        Ok(GlobalSearchHit {
            entity_type: "journal".into(),
            entity_id: row.get(0)?,
            title: row.get(1)?,
            snippet: row.get(2)?,
            context: format!("Journal · {entry_date}"),
            updated_at: row.get(4)?,
            score: rank_from_bm25(bm25),
            is_favorite: row.get::<_, i64>(6)? != 0,
            is_archived: false,
        })
    })?;
    collect(rows)
}

pub fn search_tasks(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    include_trash: bool,
    include_archived: bool,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "task") {
        return Ok(vec![]);
    }
    let mut scope = String::new();
    if !include_trash {
        scope.push_str(" AND t.deleted_at IS NULL");
    }
    if !include_archived {
        scope.push_str(" AND t.archived_at IS NULL");
    }
    let (tag_sql, has_tag) = tag_filter_sql("t", "task", filters.tag_id.as_deref());
    let dates = date_range_sql("t", filters.after.as_deref(), filters.before.as_deref());
    let project_sql = if filters.project_id.is_some() {
        " AND t.project_id = ?"
    } else {
        ""
    };
    let sql = format!(
        "SELECT t.id, t.title,
                snippet(tasks_fts, 2, char(1), char(2), '…', 16),
                COALESCE(p.name, 'Tasks'),
                t.updated_at, bm25(tasks_fts), 0, t.archived_at IS NOT NULL
         FROM tasks_fts
         JOIN tasks t ON t.id = tasks_fts.task_id
         LEFT JOIN projects p ON p.id = t.project_id
         WHERE tasks_fts MATCH ?1{scope}{tag_sql}{dates}{project_sql}
         ORDER BY bm25(tasks_fts), t.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if has_tag {
        bind.push(Box::new(filters.tag_id.clone().unwrap()));
    }
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    if let Some(pid) = &filters.project_id {
        bind.push(Box::new(pid.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), map_hit("task"))?;
    collect(rows)
}

pub fn search_calendar(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "event") {
        return Ok(vec![]);
    }
    let dates = date_range_sql("e", filters.after.as_deref(), filters.before.as_deref());
    let sql = format!(
        "SELECT e.id, e.title,
                snippet(calendar_events_fts, 2, char(1), char(2), '…', 16),
                'Calendar', e.updated_at, bm25(calendar_events_fts), 0, 0
         FROM calendar_events_fts f
         JOIN calendar_events e ON e.id = f.event_id
         WHERE calendar_events_fts MATCH ?1 AND e.deleted_at IS NULL{dates}
         ORDER BY bm25(calendar_events_fts), e.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), map_hit("event"))?;
    collect(rows)
}

pub fn search_projects(
    conn: &Connection,
    fts_query: &str,
    types: &[String],
    filters: &GlobalSearchFilters,
    include_archived: bool,
    limit: i32,
) -> AppResult<Vec<GlobalSearchHit>> {
    if !wants(types, "project") {
        return Ok(vec![]);
    }
    let arch = if include_archived {
        ""
    } else {
        " AND p.archived_at IS NULL AND p.deleted_at IS NULL"
    };
    let dates = date_range_sql("p", filters.after.as_deref(), filters.before.as_deref());
    let sql = format!(
        "SELECT p.id, p.name,
                snippet(projects_fts, 2, char(1), char(2), '…', 12),
                'Projects', p.updated_at, bm25(projects_fts), 0, p.archived_at IS NOT NULL
         FROM projects_fts f
         JOIN projects p ON p.id = f.project_id
         WHERE f MATCH ?1{arch}{dates}
         ORDER BY bm25(projects_fts), p.updated_at DESC
         LIMIT ?"
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut bind: Vec<Box<dyn rusqlite::types::ToSql>> = vec![Box::new(fts_query.to_string())];
    if let Some(a) = &filters.after {
        bind.push(Box::new(a.clone()));
    }
    if let Some(b) = &filters.before {
        bind.push(Box::new(b.clone()));
    }
    bind.push(Box::new(limit));
    let params: Vec<&dyn rusqlite::types::ToSql> = bind.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(params.as_slice(), |row| {
        let bm25: f64 = row.get(5)?;
        Ok(GlobalSearchHit {
            entity_type: "project".into(),
            entity_id: row.get(0)?,
            title: row.get(1)?,
            snippet: row.get(2)?,
            context: row.get(3)?,
            updated_at: row.get(4)?,
            score: rank_from_bm25(bm25),
            is_favorite: false,
            is_archived: row.get::<_, i64>(7)? != 0,
        })
    })?;
    collect(rows)
}

fn map_hit(entity_type: &'static str) -> impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<GlobalSearchHit> {
    move |row| {
        let bm25: f64 = row.get(5)?;
        Ok(GlobalSearchHit {
            entity_type: entity_type.to_string(),
            entity_id: row.get(0)?,
            title: row.get(1)?,
            snippet: row.get(2)?,
            context: row.get(3)?,
            updated_at: row.get(4)?,
            score: rank_from_bm25(bm25),
            is_favorite: row.get::<_, i64>(6)? != 0,
            is_archived: row.get::<_, i64>(7).unwrap_or(0) != 0,
        })
    }
}

fn rank_from_bm25(bm25: f64) -> f64 {
    (10.0 - bm25.min(10.0)).max(0.0)
}

fn collect(rows: rusqlite::MappedRows<'_, impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<GlobalSearchHit>>) -> AppResult<Vec<GlobalSearchHit>> {
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn task_fts_delete(conn: &Connection, task_id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM tasks_fts WHERE task_id = ?1", [task_id])?;
    Ok(())
}

pub fn task_fts_upsert(conn: &Connection, task_id: &str) -> AppResult<()> {
    let Some(row) = conn
        .query_row(
            "SELECT title, COALESCE(description,''), deleted_at IS NOT NULL
             FROM tasks WHERE id = ?1",
            [task_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)? != 0,
                ))
            },
        )
        .optional()?
    else {
        return task_fts_delete(conn, task_id);
    };
    if row.2 {
        return task_fts_delete(conn, task_id);
    }
    conn.execute("DELETE FROM tasks_fts WHERE task_id = ?1", [task_id])?;
    conn.execute(
        "INSERT INTO tasks_fts (task_id, title, description) VALUES (?1, ?2, ?3)",
        params![task_id, row.0, row.1],
    )?;
    Ok(())
}

pub fn calendar_event_fts_delete(conn: &Connection, event_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM calendar_events_fts WHERE event_id = ?1",
        [event_id],
    )?;
    Ok(())
}

pub fn calendar_event_fts_upsert(conn: &Connection, event_id: &str) -> AppResult<()> {
    let Some(row) = conn
        .query_row(
            "SELECT title, COALESCE(description,''), deleted_at IS NOT NULL
             FROM calendar_events WHERE id = ?1",
            [event_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)? != 0,
                ))
            },
        )
        .optional()?
    else {
        return calendar_event_fts_delete(conn, event_id);
    };
    if row.2 {
        return calendar_event_fts_delete(conn, event_id);
    }
    conn.execute(
        "DELETE FROM calendar_events_fts WHERE event_id = ?1",
        [event_id],
    )?;
    conn.execute(
        "INSERT INTO calendar_events_fts (event_id, title, description) VALUES (?1, ?2, ?3)",
        params![event_id, row.0, row.1],
    )?;
    Ok(())
}

pub fn project_fts_delete(conn: &Connection, project_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM projects_fts WHERE project_id = ?1",
        [project_id],
    )?;
    Ok(())
}

pub fn project_fts_upsert(conn: &Connection, project_id: &str) -> AppResult<()> {
    let Some(row) = conn
        .query_row(
            "SELECT name, COALESCE(description,''), deleted_at IS NOT NULL
             FROM projects WHERE id = ?1",
            [project_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)? != 0,
                ))
            },
        )
        .optional()?
    else {
        return project_fts_delete(conn, project_id);
    };
    if row.2 {
        return project_fts_delete(conn, project_id);
    }
    conn.execute(
        "DELETE FROM projects_fts WHERE project_id = ?1",
        [project_id],
    )?;
    conn.execute(
        "INSERT INTO projects_fts (project_id, name, description) VALUES (?1, ?2, ?3)",
        params![project_id, row.0, row.1],
    )?;
    Ok(())
}

pub fn reindex_tasks_fts(conn: &Connection) -> AppResult<usize> {
    conn.execute("DELETE FROM tasks_fts", [])?;
    let mut stmt = conn.prepare(
        "SELECT id, title, COALESCE(description,'') FROM tasks WHERE deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut n = 0usize;
    for row in rows {
        let (id, title, desc) = row?;
        conn.execute(
            "INSERT INTO tasks_fts (task_id, title, description) VALUES (?1, ?2, ?3)",
            params![id, title, desc],
        )?;
        n += 1;
    }
    Ok(n)
}

pub fn reindex_calendar_fts(conn: &Connection) -> AppResult<usize> {
    conn.execute("DELETE FROM calendar_events_fts", [])?;
    let mut stmt = conn.prepare(
        "SELECT id, title, COALESCE(description,'') FROM calendar_events WHERE deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut n = 0usize;
    for row in rows {
        let (id, title, desc) = row?;
        conn.execute(
            "INSERT INTO calendar_events_fts (event_id, title, description) VALUES (?1, ?2, ?3)",
            params![id, title, desc],
        )?;
        n += 1;
    }
    Ok(n)
}

pub fn reindex_projects_fts(conn: &Connection) -> AppResult<usize> {
    conn.execute("DELETE FROM projects_fts", [])?;
    let mut stmt =
        conn.prepare("SELECT id, name, COALESCE(description,'') FROM projects WHERE deleted_at IS NULL")?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    let mut n = 0usize;
    for row in rows {
        let (id, name, desc) = row?;
        conn.execute(
            "INSERT INTO projects_fts (project_id, name, description) VALUES (?1, ?2, ?3)",
            params![id, name, desc],
        )?;
        n += 1;
    }
    Ok(n)
}

pub fn tasks_fts_drift(conn: &Connection) -> AppResult<bool> {
    let live: i64 = conn.query_row(
        "SELECT COUNT(1) FROM tasks WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    let idx: i64 = conn.query_row("SELECT COUNT(1) FROM tasks_fts", [], |r| r.get(0))?;
    Ok(live != idx)
}

pub fn schema_version() -> i32 {
    SCHEMA_VERSION
}