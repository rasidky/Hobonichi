use chrono::Utc;
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::features::journal::fs::{file_name_for_date, resolve_journal_path};
use crate::features::journal::models::{
    ApplyTemplateInput, CreateJournalTemplateInput, GetJournalByDateInput, JournalEntryDetail,
    JournalEntrySummary, JournalSearchHit, JournalTemplate, ListJournalInput, SaveJournalInput,
    UpdateJournalTemplateInput,
};
use crate::features::journal::repo::{self, EntryRow};
use crate::features::notes::fs::{read_text_file, sha256_hex, write_atomic, MAX_MARKDOWN_BYTES};
use crate::features::notes::service::make_excerpt;

const STARTER_TEMPLATES: &[(&str, &str, &str)] = &[
    (
        "Daily Planner",
        "Plan your day",
        "# {{date}}\n\n## Priorities\n- \n\n## Schedule\n\n## Notes\n",
    ),
    (
        "Work Journal",
        "Capture work log",
        "# Work — {{date}}\n\n## Done\n\n## Blockers\n\n",
    ),
    (
        "Personal Reflection",
        "Evening reflection",
        "# Reflection — {{date}}\n\n## Grateful for\n\n## Learned\n\n",
    ),
    (
        "Meeting Notes",
        "Meetings template",
        "# Meetings — {{date}}\n\n## Attendees\n\n## Notes\n\n## Actions\n",
    ),
    (
        "Weekly Review",
        "End of week",
        "# Weekly review — {{date}}\n\n## Wins\n\n## Next week\n",
    ),
    (
        "Monthly Review",
        "End of month",
        "# Monthly review — {{date}}\n\n## Highlights\n\n## Goals\n",
    ),
    (
        "Project Progress",
        "Project log",
        "# Project — {{date}}\n\n## Progress\n\n## Risks\n",
    ),
];

pub fn ensure_starter_templates(conn: &Connection) -> AppResult<()> {
    if repo::template_count(conn)? > 0 {
        return Ok(());
    }
    for (i, (name, desc, body)) in STARTER_TEMPLATES.iter().enumerate() {
        repo::insert_template(
            conn,
            name,
            desc,
            body,
            true,
            i == 0,
            i as i64,
        )?;
    }
    Ok(())
}

pub fn sync_fts_if_needed(conn: &Connection) -> AppResult<()> {
    let count_fts: i64 = conn.query_row(
        "SELECT COUNT(1) FROM journal_entries_fts",
        [],
        |r| r.get(0),
    )?;
    let count_rows: i64 = conn.query_row(
        "SELECT COUNT(1) FROM journal_entries WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    if count_fts >= count_rows {
        return Ok(());
    }
    let mut stmt = conn.prepare(
        "SELECT id, title, excerpt FROM journal_entries WHERE deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;
    for row in rows {
        let (id, title, excerpt) = row?;
        repo::fts_upsert(conn, &id, &title, &excerpt)?;
    }
    Ok(())
}

fn migrate_legacy_body(conn: &Connection, paths: &WorkspacePaths, row: &mut EntryRow) -> AppResult<()> {
    if !row.file_path.is_empty() {
        return Ok(());
    }
    let file_path = file_name_for_date(&row.entry_date)?;
    let abs = resolve_journal_path(&paths.journal, &file_path)?;
    let body = row.body_legacy.clone();
    write_atomic(&abs, &body)?;
    row.file_path = file_path.clone();
    row.content_hash = sha256_hex(&body);
    row.excerpt = make_excerpt(&body);
    conn.execute(
        "UPDATE journal_entries SET file_path = ?2, body = '', content_hash = ?3, excerpt = ?4 WHERE id = ?1",
        params![row.id, file_path, row.content_hash, row.excerpt],
    )?;
    Ok(())
}

fn read_body(paths: &WorkspacePaths, row: &EntryRow) -> AppResult<String> {
    let path = resolve_journal_path(&paths.journal, &row.file_path)?;
    read_text_file(&path, MAX_MARKDOWN_BYTES)
}

pub fn get_or_create_for_date(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: GetJournalByDateInput,
) -> AppResult<JournalEntryDetail> {
    if chrono::NaiveDate::parse_from_str(&input.entry_date, "%Y-%m-%d").is_err() {
        return Err(AppError::validation("entry_date must be YYYY-MM-DD"));
    }
  if let Some(mut row) = repo::get_by_date(conn, &input.entry_date)? {
        migrate_legacy_body(conn, paths, &mut row)?;
        if !row.body_legacy.is_empty() && row.file_path.len() > 0 {
            repo::update_entry_meta(
                conn,
                &row.id,
                &row.title,
                &row.content_hash,
                &row.excerpt,
                &Utc::now().to_rfc3339(),
            )?;
        }
        return detail_from_row(conn, paths, &row);
    }
    let now = Utc::now().to_rfc3339();
    let file_path = file_name_for_date(&input.entry_date)?;
    let default_title = format!("Journal {}", input.entry_date);
    let mut body = String::new();
    if let Some(tpl) = default_template_body(conn)? {
        body = render_template(&tpl, &input.entry_date);
    }
    write_atomic(
        &resolve_journal_path(&paths.journal, &file_path)?,
        &body,
    )?;
    let hash = sha256_hex(&body);
    let excerpt = make_excerpt(&body);
    let row = EntryRow {
        id: Uuid::new_v4().to_string(),
        entry_date: input.entry_date.clone(),
        title: default_title,
        file_path,
        content_hash: hash.clone(),
        excerpt: excerpt.clone(),
        is_favorite: false,
        created_at: now.clone(),
        updated_at: now,
        body_legacy: String::new(),
    };
    repo::insert_entry(conn, &row)?;
    repo::fts_upsert(conn, &row.id, &row.title, &excerpt)?;
    detail_from_row(conn, paths, &row)
}

fn default_template_body(conn: &Connection) -> AppResult<Option<String>> {
    ensure_starter_templates(conn)?;
    let templates = repo::list_templates(conn)?;
    Ok(templates
        .into_iter()
        .find(|t| t.is_default_daily)
        .map(|t| t.body_template))
}

pub fn render_template(raw: &str, entry_date: &str) -> String {
    raw.replace("{{date}}", entry_date)
        .replace("{{time}}", &Utc::now().format("%H:%M").to_string())
}

fn detail_from_row(
    conn: &Connection,
    paths: &WorkspacePaths,
    row: &EntryRow,
) -> AppResult<JournalEntryDetail> {
    let body = read_body(paths, row)?;
    let tags = repo::tags_for_entry(conn, &row.id)?;
    let links = repo::list_links(conn, &row.id)?;
    Ok(JournalEntryDetail {
        entry: JournalEntrySummary {
            id: row.id.clone(),
            entry_date: row.entry_date.clone(),
            title: row.title.clone(),
            excerpt: row.excerpt.clone(),
            is_favorite: row.is_favorite,
            updated_at: row.updated_at.clone(),
        },
        body,
        content_hash: row.content_hash.clone(),
        tags,
        links,
    })
}

pub fn save_entry(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: SaveJournalInput,
) -> AppResult<JournalEntryDetail> {
    let row = repo::get_by_id(conn, &input.id)?;
    if let Some(expected) = &input.content_hash {
        if !expected.is_empty() && expected != &row.content_hash {
            return Err(AppError::external_change(
                "journal entry was modified elsewhere",
            ));
        }
    }
    let path = resolve_journal_path(&paths.journal, &row.file_path)?;
    write_atomic(&path, &input.body)?;
    let hash = sha256_hex(&input.body);
    let excerpt = make_excerpt(&input.body);
    let now = Utc::now().to_rfc3339();
    repo::update_entry_meta(conn, &row.id, input.title.trim(), &hash, &excerpt, &now)?;
    repo::set_tags(conn, &row.id, &input.tag_ids)?;
    repo::fts_upsert(conn, &row.id, input.title.trim(), &excerpt)?;
    let updated = repo::get_by_id(conn, &row.id)?;
    detail_from_row(conn, paths, &updated)
}

pub fn list_entries(conn: &Connection, input: ListJournalInput) -> AppResult<Vec<JournalEntrySummary>> {
    repo::list_entries(
        conn,
        input.from_date.as_deref(),
        input.to_date.as_deref(),
        input.favorites_only,
    )
}

pub fn search(conn: &Connection, query: &str) -> AppResult<Vec<JournalSearchHit>> {
    repo::search(conn, query, 40)
}

pub fn apply_template(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ApplyTemplateInput,
) -> AppResult<JournalEntryDetail> {
    let tpl = repo::get_template(conn, &input.template_id)?;
    let row = repo::get_by_id(conn, &input.entry_id)?;
    let entry_id = row.id.clone();
    let mut body = read_body(paths, &row)?;
    let rendered = render_template(&tpl.body_template, &row.entry_date);
    if input.append {
        if !body.is_empty() {
            body.push_str("\n\n");
        }
        body.push_str(&rendered);
    } else if body.trim().is_empty() {
        body = rendered;
    } else {
        return Err(AppError::validation(
            "entry has content; use append mode or clear first",
        ));
    }
    let tag_ids = repo::tags_for_entry(conn, &entry_id)?
        .into_iter()
        .map(|t| t.id)
        .collect();
    save_entry(
        conn,
        paths,
        SaveJournalInput {
            id: entry_id,
            title: row.title,
            body,
            content_hash: Some(String::new()),
            tag_ids,
        },
    )
}

pub fn list_templates(conn: &Connection) -> AppResult<Vec<JournalTemplate>> {
    ensure_starter_templates(conn)?;
    repo::list_templates(conn)
}

pub fn create_template(
    conn: &Connection,
    input: CreateJournalTemplateInput,
) -> AppResult<JournalTemplate> {
    let order = repo::template_count(conn)?;
    repo::insert_template(
        conn,
        input.name.trim(),
        input.description.as_deref().unwrap_or_default(),
        &input.body_template,
        false,
        input.is_default_daily.unwrap_or(false),
        order,
    )
}

pub fn update_template(conn: &Connection, input: UpdateJournalTemplateInput) -> AppResult<()> {
    repo::update_template(
        conn,
        &input.id,
        input.name.trim(),
        &input.description,
        &input.body_template,
        input.is_default_daily,
    )
}

pub fn delete_template(conn: &Connection, id: &str) -> AppResult<()> {
    repo::delete_template(conn, id)
}

pub fn duplicate_template(conn: &Connection, id: &str) -> AppResult<JournalTemplate> {
    let tpl = repo::get_template(conn, id)?;
    let order = repo::template_count(conn)?;
    repo::insert_template(
        conn,
        &format!("{} (copy)", tpl.name),
        &tpl.description,
        &tpl.body_template,
        false,
        false,
        order,
    )
}

pub fn toggle_favorite(conn: &Connection, id: &str) -> AppResult<()> {
    let row = repo::get_by_id(conn, id)?;
    repo::set_favorite(conn, id, !row.is_favorite)
}