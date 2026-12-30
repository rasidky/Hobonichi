use chrono::Utc;
use rusqlite::Connection;

use crate::core::error::AppResult;
use crate::core::paths::WorkspacePaths;
use crate::features::files::service as files_service;
use crate::features::journal::service as journal_service;
use crate::features::notes::repo::build_fts_query;
use crate::features::notes::service as notes_service;
use crate::features::search::models::{
    GlobalSearchHit, GlobalSearchInput, GlobalSearchResult, SearchIndexStatus,
};
use crate::features::search::repo::{self, schema_version};
use crate::features::sql::service as sql_service;

pub fn sync_derived_indices(conn: &Connection, paths: &WorkspacePaths) -> AppResult<()> {
    notes_service::sync_index_if_needed(conn, paths)?;
    sql_service::sync_index_if_needed(conn, paths)?;
    files_service::sync_index_if_needed(conn, paths)?;
    journal_service::sync_fts_if_needed(conn)?;
    if repo::tasks_fts_drift(conn)? {
        repo::reindex_tasks_fts(conn)?;
    }
    let events_idx: i64 = conn.query_row("SELECT COUNT(1) FROM calendar_events_fts", [], |r| r.get(0))?;
    let events_live: i64 = conn.query_row(
        "SELECT COUNT(1) FROM calendar_events WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    if events_idx != events_live {
        repo::reindex_calendar_fts(conn)?;
    }
    let proj_idx: i64 = conn.query_row("SELECT COUNT(1) FROM projects_fts", [], |r| r.get(0))?;
    let proj_live: i64 = conn.query_row(
        "SELECT COUNT(1) FROM projects WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    if proj_idx != proj_live {
        repo::reindex_projects_fts(conn)?;
    }
    repo::set_index_state(conn, "schema_version", &schema_version().to_string())?;
    Ok(())
}

pub fn reindex_all(conn: &Connection, paths: &WorkspacePaths) -> AppResult<SearchIndexStatus> {
    notes_service::reindex_all(conn, paths)?;
    sql_service::reindex_all(conn, paths)?;
    crate::features::files::repo::reindex_all(conn)?;
    journal_service::sync_fts_if_needed(conn)?;
    let tasks = repo::reindex_tasks_fts(conn)?;
    let events = repo::reindex_calendar_fts(conn)?;
    let projects = repo::reindex_projects_fts(conn)?;
    let now = Utc::now().to_rfc3339();
    repo::set_index_state(conn, "last_rebuild_at", &now)?;
    repo::set_index_state(conn, "schema_version", &schema_version().to_string())?;
    Ok(SearchIndexStatus {
        schema_version: schema_version(),
        last_rebuild_at: Some(now),
        tasks_indexed: tasks as i64,
        events_indexed: events as i64,
        projects_indexed: projects as i64,
    })
}

pub fn index_status(conn: &Connection) -> AppResult<SearchIndexStatus> {
    let tasks_indexed: i64 = conn.query_row("SELECT COUNT(1) FROM tasks_fts", [], |r| r.get(0))?;
    let events_indexed: i64 =
        conn.query_row("SELECT COUNT(1) FROM calendar_events_fts", [], |r| r.get(0))?;
    let projects_indexed: i64 =
        conn.query_row("SELECT COUNT(1) FROM projects_fts", [], |r| r.get(0))?;
    let last = repo::get_index_state(conn, "last_rebuild_at")?;
    Ok(SearchIndexStatus {
        schema_version: schema_version(),
        last_rebuild_at: last,
        tasks_indexed,
        events_indexed,
        projects_indexed,
    })
}

fn boost_score(query: &str, hit: &mut GlobalSearchHit) {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return;
    }
    let title = hit.title.to_lowercase();
    if title == q {
        hit.score += 100.0;
    } else if title.starts_with(&q) {
        hit.score += 40.0;
    }
    if hit.is_favorite {
        hit.score += 8.0;
    }
}

pub fn global_search(conn: &Connection, input: GlobalSearchInput) -> AppResult<GlobalSearchResult> {
    let raw = input.query.trim().to_string();
    if raw.is_empty() {
        return Ok(GlobalSearchResult {
            hits: vec![],
            query: raw,
            total_estimate: 0,
        });
    }
    let Some(fts_query) = build_fts_query(&raw) else {
        return Ok(GlobalSearchResult {
            hits: vec![],
            query: raw.clone(),
            total_estimate: 0,
        });
    };

    let per_source = (input.limit + input.offset).max(20).min(80);
    let tag = input.tag_id.as_deref();
    let project = input.project_id.as_deref();

    let mut hits = Vec::new();
    hits.extend(repo::search_notes(
        conn,
        &fts_query,
        &input.entity_types,
        tag,
        input.include_trash,
        per_source,
    )?);
    hits.extend(repo::search_sql(
        conn,
        &fts_query,
        &input.entity_types,
        tag,
        input.include_trash,
        per_source,
    )?);
    hits.extend(repo::search_files(
        conn,
        &fts_query,
        &input.entity_types,
        project,
        input.include_trash,
        per_source,
    )?);
    hits.extend(repo::search_journal(
        conn,
        &fts_query,
        &input.entity_types,
        per_source,
    )?);
    hits.extend(repo::search_tasks(
        conn,
        &fts_query,
        &input.entity_types,
        project,
        input.include_trash,
        input.include_archived,
        per_source,
    )?);
    hits.extend(repo::search_calendar(
        conn,
        &fts_query,
        &input.entity_types,
        per_source,
    )?);
    hits.extend(repo::search_projects(
        conn,
        &fts_query,
        &input.entity_types,
        input.include_archived,
        per_source,
    )?);

    for hit in &mut hits {
        boost_score(&raw, hit);
    }
    hits.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(b.updated_at.cmp(&a.updated_at))
    });

    let total = hits.len() as i32;
    let start = input.offset.max(0) as usize;
    let end = (start + input.limit.max(1) as usize).min(hits.len());
    let page = if start < hits.len() {
        hits[start..end].to_vec()
    } else {
        vec![]
    };

    Ok(GlobalSearchResult {
        hits: page,
        query: raw,
        total_estimate: total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations;
    use rusqlite::Connection;

    #[test]
    fn empty_query_returns_no_hits() {
        let conn = Connection::open_in_memory().unwrap();
        migrations::run_pending(&conn).unwrap();
        let result = global_search(
            &conn,
            GlobalSearchInput {
                query: "   ".into(),
                entity_types: vec![],
                project_id: None,
                tag_id: None,
                include_trash: false,
                include_archived: false,
                limit: 10,
                offset: 0,
            },
        )
        .unwrap();
        assert!(result.hits.is_empty());
    }
}