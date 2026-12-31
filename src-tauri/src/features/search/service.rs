use chrono::Utc;
use rusqlite::{Connection, OptionalExtension};

use crate::core::error::AppResult;
use crate::core::paths::WorkspacePaths;
use crate::features::files::service as files_service;
use crate::features::journal::service as journal_service;
use crate::features::notes::repo::build_fts_query;
use crate::features::notes::service as notes_service;
use crate::features::search::filters::GlobalSearchFilters;
use crate::features::search::models::{
    CreateSavedSearchInput, GlobalSearchHit, GlobalSearchInput, GlobalSearchResult,
    SearchBenchmarkResult, SearchBenchmarkSample, SearchIndexStatus, SavedSearch,
    UpdateSavedSearchInput,
};
use crate::features::search::query_parse::{parse_search_query, ParsedSearchQuery};
use crate::features::search::repo::{self, schema_version};
use crate::features::search::saved;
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
    files_service::reindex_fts_all(conn, paths, true)?;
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

    let parsed = parse_search_query(&raw);
    let fts_query = resolve_fts_query(&parsed)?;
    let Some(fts_query) = fts_query else {
        return Ok(GlobalSearchResult {
            hits: vec![],
            query: raw.clone(),
            total_estimate: 0,
        });
    };

    let entity_types = merge_entity_types(&input.entity_types, &parsed.entity_types);
    let mut filters = build_filters(conn, &parsed, &input)?;
    if parsed.is_favorite {
        filters.favorites_only = true;
    }
    let include_trash = input.include_trash || parsed.is_trash;
    let include_archived = input.include_archived || parsed.is_archived;

    let per_source = (input.limit + input.offset).max(20).min(80);

    let mut hits = Vec::new();
    hits.extend(repo::search_notes(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        include_trash,
        per_source,
    )?);
    hits.extend(repo::search_sql(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        include_trash,
        per_source,
    )?);
    hits.extend(repo::search_files(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        include_trash,
        per_source,
    )?);
    hits.extend(repo::search_journal(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        per_source,
    )?);
    hits.extend(repo::search_tasks(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        include_trash,
        include_archived,
        per_source,
    )?);
    hits.extend(repo::search_calendar(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        per_source,
    )?);
    hits.extend(repo::search_projects(
        conn,
        &fts_query,
        &entity_types,
        &filters,
        include_archived,
        per_source,
    )?);

    let boost_text = if parsed.free_text.is_empty() {
        raw.as_str()
    } else {
        parsed.free_text.as_str()
    };
    for hit in &mut hits {
        boost_score(boost_text, hit);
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

fn resolve_fts_query(parsed: &ParsedSearchQuery) -> AppResult<Option<String>> {
    if !parsed.free_text.is_empty() {
        return Ok(build_fts_query(&parsed.free_text));
    }
    if parsed.is_favorite
        || parsed.is_archived
        || parsed.is_trash
        || parsed.tag.is_some()
        || parsed.project.is_some()
        || parsed.after.is_some()
        || parsed.before.is_some()
        || parsed.ext.is_some()
        || parsed.dialect.is_some()
        || !parsed.entity_types.is_empty()
    {
        return Ok(Some("*".to_string()));
    }
    Ok(None)
}

fn merge_entity_types(input: &[String], parsed: &[String]) -> Vec<String> {
    if parsed.is_empty() {
        return input.to_vec();
    }
    if input.is_empty() {
        return parsed.to_vec();
    }
    input
        .iter()
        .filter(|t| parsed.iter().any(|p| p == *t))
        .cloned()
        .collect()
}

fn build_filters(
    conn: &Connection,
    parsed: &ParsedSearchQuery,
    input: &GlobalSearchInput,
) -> AppResult<GlobalSearchFilters> {
    let tag_id = match (&parsed.tag, &input.tag_id) {
        (Some(name), _) => resolve_tag_id(conn, name)?,
        (None, Some(id)) => Some(id.clone()),
        _ => None,
    };
    let project_id = match (&parsed.project, &input.project_id) {
        (Some(name), _) => resolve_project_id(conn, name)?,
        (None, Some(id)) => Some(id.clone()),
        _ => None,
    };
    Ok(GlobalSearchFilters {
        tag_id,
        project_id,
        after: parsed.after.clone(),
        before: parsed.before.clone(),
        file_ext: parsed.ext.clone(),
        sql_dialect: parsed.dialect.clone(),
        favorites_only: false,
    })
}

fn resolve_tag_id(conn: &Connection, needle: &str) -> AppResult<Option<String>> {
    conn.query_row(
        "SELECT id FROM tags WHERE id = ?1 OR lower(name) = lower(?1) LIMIT 1",
        [needle],
        |r| r.get(0),
    )
    .optional()
    .map_err(Into::into)
}

fn resolve_project_id(conn: &Connection, needle: &str) -> AppResult<Option<String>> {
    conn.query_row(
        "SELECT id FROM projects WHERE (id = ?1 OR lower(name) = lower(?1)) AND deleted_at IS NULL LIMIT 1",
        [needle],
        |r| r.get(0),
    )
    .optional()
    .map_err(Into::into)
}

pub fn list_saved_searches(conn: &Connection) -> AppResult<Vec<SavedSearch>> {
    saved::list_saved(conn)
}

pub fn create_saved_search(conn: &Connection, input: CreateSavedSearchInput) -> AppResult<SavedSearch> {
    saved::create_saved(conn, input)
}

pub fn update_saved_search(conn: &Connection, input: UpdateSavedSearchInput) -> AppResult<SavedSearch> {
    saved::update_saved(conn, input)
}

pub fn delete_saved_search(conn: &Connection, id: &str) -> AppResult<()> {
    saved::delete_saved(conn, id)
}

pub fn benchmark_search(conn: &Connection) -> AppResult<SearchBenchmarkResult> {
    let samples = [
        "meeting",
        "type:task deploy",
        "type:note is:favorite",
        "ext:md",
    ];
    let mut per_query_ms = Vec::new();
    let started = std::time::Instant::now();
    for query in samples {
        let t0 = std::time::Instant::now();
        let result = global_search(
            conn,
            GlobalSearchInput {
                query: query.into(),
                entity_types: vec![],
                project_id: None,
                tag_id: None,
                include_trash: false,
                include_archived: false,
                limit: 25,
                offset: 0,
            },
        )?;
        per_query_ms.push(SearchBenchmarkSample {
            query: query.into(),
            duration_ms: t0.elapsed().as_secs_f64() * 1000.0,
            hit_count: result.total_estimate,
        });
    }
    Ok(SearchBenchmarkResult {
        iterations: samples.len() as i32,
        total_ms: started.elapsed().as_secs_f64() * 1000.0,
        per_query_ms,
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