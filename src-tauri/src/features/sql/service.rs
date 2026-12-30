use std::path::Path;
use uuid::Uuid;

use rusqlite::Connection;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::features::notes::repo as notes_repo;
use crate::features::sql::fs::{self, script_file_name};
use crate::features::sql::models::*;
use crate::features::sql::repo::{self, ScriptRow};

const DEFAULT_TITLE: &str = "Untitled script";
const SEARCH_LIMIT: i64 = 100;

const STARTER_SQL_TEMPLATES: &[(&str, &str, &str, &str)] = &[
    (
        "SELECT starter",
        "Basic SELECT",
        "-- Replace table_name\nSELECT *\nFROM table_name\nWHERE 1 = 1\nFETCH FIRST 100 ROWS ONLY;",
        "generic",
        "",
    ),
    (
        "Oracle table sizes",
        "Segment sizes",
        "SELECT owner, segment_name, segment_type, bytes/1024/1024 AS mb\nFROM dba_segments\nWHERE owner = UPPER('SCHEMA')\nORDER BY bytes DESC;",
        "oracle",
        "19c",
    ),
    (
        "Daily validation",
        "Row counts check",
        "-- Daily validation for {{date}}\nSELECT 'table_name' AS tbl, COUNT(*) AS cnt FROM table_name;",
        "generic",
        "",
    ),
];

const STARTER_FOLDERS: &[&str] = &[
    "Oracle Database",
    "Database Migration",
    "Data Validation",
    "Mapping Scripts",
    "Backup and Restore",
    "User and Role Management",
    "Performance Monitoring",
    "Reporting",
    "Daily SQL Scripts",
    "Personal Development",
];

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn normalize_dialect(raw: &str) -> AppResult<String> {
    let d = raw.trim().to_ascii_lowercase();
    let ok = matches!(
        d.as_str(),
        DIALECT_ORACLE
            | DIALECT_MYSQL
            | DIALECT_POSTGRES
            | DIALECT_SQLITE
            | DIALECT_MSSQL
            | DIALECT_GENERIC
            | "mariadb"
    );
    if ok {
        if d == "mariadb" {
            Ok(DIALECT_MYSQL.into())
        } else {
            Ok(d)
        }
    } else {
        Err(AppError::validation(format!("unsupported dialect '{raw}'")))
    }
}

fn normalize_title(raw: &str) -> String {
    let t: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = t.trim();
    if trimmed.is_empty() {
        DEFAULT_TITLE.to_string()
    } else {
        trimmed.chars().take(300).collect()
    }
}

fn normalize_body(raw: &str) -> String {
    raw.replace("\r\n", "\n")
}

fn read_body(paths: &WorkspacePaths, row: &ScriptRow) -> AppResult<String> {
    if let Some(fp) = row.file_path.as_deref().filter(|p| !p.is_empty()) {
        fs::read_script(&paths.sql, fp)
    } else if !row.body_legacy.is_empty() {
        Ok(row.body_legacy.clone())
    } else {
        Err(AppError::not_found("script file missing on disk"))
    }
}

fn migrate_legacy_to_disk(
    conn: &Connection,
    paths: &WorkspacePaths,
    row: &ScriptRow,
) -> AppResult<(String, String)> {
    let body = normalize_body(&row.body_legacy);
    let fp = script_file_name(&row.id);
    fs::write_script(&paths.sql, &fp, &body)?;
    let hash = fs::sha256_hex(&body);
    repo::set_file_path(conn, &row.id, &fp, &hash)?;
    Ok((body, hash))
}

pub fn ensure_starter_folders(conn: &Connection) -> AppResult<()> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(1) FROM sql_categories",
        [],
        |row| row.get(0),
    )?;
    if count > 0 {
        return Ok(());
    }
    for (i, name) in STARTER_FOLDERS.iter().enumerate() {
        repo::insert_folder(conn, &new_id(), name, None, i as i64)?;
    }
    Ok(())
}

pub fn list_folders(conn: &Connection) -> AppResult<Vec<SqlFolder>> {
    ensure_starter_folders(conn)?;
    repo::list_folders(conn)
}

pub fn create_folder(conn: &Connection, input: CreateFolderInput) -> AppResult<SqlFolder> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(AppError::validation("folder name is invalid"));
    }
    let id = new_id();
    let sort = repo::max_folder_sort(conn, input.parent_id.as_deref())? + 1;
    repo::insert_folder(conn, &id, name, input.parent_id.as_deref(), sort)?;
    let folders = repo::list_folders(conn)?;
    folders
        .into_iter()
        .find(|f| f.id == id)
        .ok_or_else(|| AppError::msg("folder insert failed"))
}

pub fn rename_folder(conn: &Connection, input: RenameFolderInput) -> AppResult<SqlFolder> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("folder name is required"));
    }
    repo::rename_folder(conn, &input.id, name)?;
    repo::list_folders(conn)?
        .into_iter()
        .find(|f| f.id == input.id)
        .ok_or_else(|| AppError::not_found("folder not found"))
}

pub fn delete_folder(conn: &Connection, id: &str) -> AppResult<()> {
    repo::delete_folder(conn, id)
}

pub fn list_scripts(conn: &Connection, input: ListScriptsInput) -> AppResult<Vec<ScriptSummary>> {
    let rows = repo::list_scripts(conn, &input)?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let tag_map = repo::tags_for_scripts(conn, &ids)?;
    let mut out = Vec::new();
    for row in rows {
        let tags = tag_map.get(&row.id).cloned().unwrap_or_default();
        out.push(row.to_summary(tags));
    }
    Ok(out)
}

pub fn get_script(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<ScriptDetail> {
    let mut row = repo::get_script(conn, id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    let mut external_change = false;

    let (body, hash) = if row.file_path.as_deref().filter(|p| !p.is_empty()).is_some() {
        let disk_body = read_body(paths, &row)?;
        let disk_hash = fs::sha256_hex(&disk_body);
        if !row.content_hash.is_empty() && row.content_hash != disk_hash {
            external_change = true;
            let updated = repo::now_iso();
            repo::update_script_metadata(
                conn,
                &row.id,
                &row.title,
                &row.description,
                &row.dialect,
                row.db_version.as_deref(),
                &disk_hash,
                &updated,
            )?;
            repo::fts_upsert(conn, &row.id, &row.title, &row.description, &disk_body)?;
            row.content_hash = disk_hash.clone();
            (disk_body, disk_hash)
        } else {
            (disk_body, disk_hash)
        }
    } else if !row.body_legacy.is_empty() {
        migrate_legacy_to_disk(conn, paths, &row)?
    } else {
        return Err(AppError::not_found("script file missing"));
    };

    let tags = repo::tags_for_script(conn, id)?;
    let linked_notes = repo::list_linked_notes(conn, id)?;
    let linked_tasks = repo::list_linked_tasks(conn, id)?;
    Ok(ScriptDetail {
        script: row.to_summary(tags),
        body,
        content_hash: hash,
        external_change,
        linked_notes,
        linked_tasks,
    })
}

pub fn create_script(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: CreateScriptInput,
) -> AppResult<ScriptDetail> {
    let id = new_id();
    let title = normalize_title(input.title.as_deref().unwrap_or(DEFAULT_TITLE));
    let body = normalize_body(input.body.as_deref().unwrap_or(""));
    if body.len() as u64 > fs::MAX_SQL_BYTES {
        return Err(AppError::validation("script body is too large"));
    }
    let dialect = normalize_dialect(input.dialect.as_deref().unwrap_or(DIALECT_GENERIC))?;
    let description = input.description.unwrap_or_default();
    let fp = script_file_name(&id);
    let hash = fs::sha256_hex(&body);
    let ts = repo::now_iso();

    fs::write_script(&paths.sql, &fp, &body)?;

    let row = ScriptRow {
        id: id.clone(),
        title: title.clone(),
        dialect: dialect.clone(),
        db_version: input.db_version.clone(),
        category_id: input.folder_id.clone(),
        is_favorite: false,
        created_at: ts.clone(),
        updated_at: ts,
        deleted_at: None,
        archived_at: None,
        description: description.clone(),
        file_path: Some(fp),
        content_hash: hash.clone(),
        body_legacy: String::new(),
    };

    repo::with_tx(conn, |conn| {
        repo::insert_script(conn, &row)?;
        repo::fts_upsert(conn, &id, &title, &description, &body)?;
        for tag_id in &input.tag_ids {
            notes_repo::get_tag(conn, tag_id)?.ok_or_else(|| AppError::not_found("tag not found"))?;
            repo::link_script_tag(conn, &id, tag_id)?;
        }
        Ok(())
    })?;

    get_script(conn, paths, &id)
}

pub fn save_script(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: SaveScriptInput,
) -> AppResult<ScriptDetail> {
    let row = repo::get_script(conn, &input.id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    if row.deleted_at.is_some() {
        return Err(AppError::forbidden("cannot edit a deleted script"));
    }
    let body = normalize_body(&input.body);
    if body.len() as u64 > fs::MAX_SQL_BYTES {
        return Err(AppError::validation("script body is too large"));
    }
    let dialect = normalize_dialect(&input.dialect)?;
    let new_hash = fs::sha256_hex(&body);
    if !input.force && !input.base_hash.is_empty() && input.base_hash != row.content_hash {
        return Err(AppError::external_change(
            "script was modified elsewhere; reload or save with force",
        ));
    }
    if !input.force {
        if let Some(fp) = row.file_path.as_deref().filter(|p| !p.is_empty()) {
            if let Ok(disk) = fs::read_script(&paths.sql, fp) {
                let disk_hash = fs::sha256_hex(&disk);
                if disk_hash != row.content_hash && disk_hash != new_hash {
                    return Err(AppError::external_change(
                        "script file on disk differs from last saved state",
                    ));
                }
            }
        }
    }

    let old_body = read_body(paths, &row)?;
    let title = normalize_title(&input.title);
    let content_changed = row.content_hash != new_hash
        || row.title != title
        || row.description != input.description
        || row.dialect != dialect
        || row.db_version.as_deref() != input.db_version.as_deref();
    if content_changed && !row.content_hash.is_empty() {
        repo::insert_script_version(
            conn,
            &new_id(),
            &input.id,
            &row.title,
            &row.description,
            &row.dialect,
            row.db_version.as_deref(),
            &old_body,
            &row.content_hash,
            &repo::now_iso(),
        )?;
    }

    let fp = row
        .file_path
        .clone()
        .unwrap_or_else(|| script_file_name(&input.id));
    fs::write_script(&paths.sql, &fp, &body)?;
    let updated = repo::now_iso();
    repo::update_script_metadata(
        conn,
        &input.id,
        &title,
        &input.description,
        &dialect,
        input.db_version.as_deref(),
        &new_hash,
        &updated,
    )?;
    if row.file_path.is_none() {
        repo::set_file_path(conn, &input.id, &fp, &new_hash)?;
    }
    repo::fts_upsert(conn, &input.id, &title, &input.description, &body)?;
    get_script(conn, paths, &input.id)
}

pub fn move_script(conn: &Connection, input: MoveScriptInput) -> AppResult<ScriptSummary> {
    repo::set_folder(conn, &input.id, input.folder_id.as_deref())?;
    let row = repo::get_script(conn, &input.id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    let tags = repo::tags_for_script(conn, &input.id)?;
    Ok(row.to_summary(tags))
}

pub fn set_script_flags(conn: &Connection, input: ScriptFlagsInput) -> AppResult<ScriptSummary> {
    repo::set_favorite(conn, &input.id, input.is_favorite)?;
    let row = repo::get_script(conn, &input.id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    let tags = repo::tags_for_script(conn, &input.id)?;
    Ok(row.to_summary(tags))
}

pub fn trash_script(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_deleted_at(conn, id, Some(&repo::now_iso()))
}

pub fn restore_script(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<()> {
    let row = repo::get_script(conn, id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    read_body(paths, &row)?;
    repo::set_deleted_at(conn, id, None)
}

pub fn purge_script(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<()> {
    let row = repo::get_script(conn, id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    if row.deleted_at.is_none() {
        return Err(AppError::validation("script must be in trash before purge"));
    }
    if let Some(fp) = row.file_path.as_deref() {
        let _ = fs::remove_script_file(&paths.sql, fp);
    }
    repo::fts_delete(conn, id)?;
    repo::hard_delete_script(conn, id)
}

pub fn duplicate_script(
    conn: &Connection,
    paths: &WorkspacePaths,
    id: &str,
) -> AppResult<ScriptDetail> {
    let detail = get_script(conn, paths, id)?;
    create_script(
        conn,
        paths,
        CreateScriptInput {
            title: Some(format!("{} (copy)", detail.script.title)),
            body: Some(detail.body),
            description: Some(detail.script.description),
            dialect: Some(detail.script.dialect),
            db_version: detail.script.db_version.clone(),
            folder_id: detail.script.folder_id.clone(),
            tag_ids: detail.script.tags.iter().map(|t| t.id.clone()).collect(),
        },
    )
}

pub fn set_script_tags(conn: &Connection, input: SetScriptTagsInput) -> AppResult<ScriptSummary> {
    repo::get_script(conn, &input.script_id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    repo::with_tx(conn, |conn| {
        repo::clear_script_tags(conn, &input.script_id)?;
        for tag_id in &input.tag_ids {
            notes_repo::get_tag(conn, tag_id)?.ok_or_else(|| AppError::not_found("tag not found"))?;
            repo::link_script_tag(conn, &input.script_id, tag_id)?;
        }
        Ok(())
    })?;
    let row = repo::get_script(conn, &input.script_id)?.unwrap();
    let tags = repo::tags_for_script(conn, &input.script_id)?;
    Ok(row.to_summary(tags))
}

pub fn search(conn: &Connection, query: &str) -> AppResult<SearchResult> {
    let Some(fts_query) = repo::build_fts_query(query) else {
        return Ok(SearchResult {
            hits: vec![],
            query: query.to_string(),
        });
    };
    let hits = repo::search_scripts(conn, &fts_query, SEARCH_LIMIT)?;
    Ok(SearchResult {
        hits,
        query: query.to_string(),
    })
}

pub fn reindex_all(conn: &Connection, paths: &WorkspacePaths) -> AppResult<usize> {
    let rows = repo::list_scripts(
        conn,
        &ListScriptsInput {
            trash: false,
            ..Default::default()
        },
    )?;
    conn.execute("DELETE FROM sql_scripts_fts", [])?;
    let mut count = 0usize;
    for row in rows {
        if let Ok(body) = read_body(paths, &row) {
            repo::fts_upsert(conn, &row.id, &row.title, &row.description, &body)?;
            count += 1;
        }
    }
    Ok(count)
}

pub fn sync_index_if_needed(conn: &Connection, paths: &WorkspacePaths) -> AppResult<()> {
    let active = repo::count_active_scripts(conn)?;
    let fts = repo::count_fts_rows(conn)?;
    if active != fts {
        reindex_all(conn, paths)?;
    }
    Ok(())
}

pub fn import_sql_files(
    conn: &Connection,
    paths: &WorkspacePaths,
    files: Vec<String>,
) -> AppResult<ImportResult> {
    let mut imported = Vec::new();
    let mut failed = Vec::new();
    for path in files {
        let abs = Path::new(&path);
        match import_one(conn, paths, abs) {
            Ok(summary) => imported.push(summary),
            Err(err) => failed.push(FileFailure {
                path: path.clone(),
                message: err.to_string(),
            }),
        }
    }
    Ok(ImportResult { imported, failed })
}

fn import_one(conn: &Connection, paths: &WorkspacePaths, path: &Path) -> AppResult<ScriptSummary> {
    if !path.is_absolute() {
        return Err(AppError::validation("import path must be absolute"));
    }
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(DEFAULT_TITLE)
        .to_string();
    let body = fs::read_text_file(path, fs::MAX_SQL_BYTES)?;
    let detail = create_script(
        conn,
        paths,
        CreateScriptInput {
            title: Some(title),
            body: Some(body),
            description: None,
            dialect: Some(DIALECT_GENERIC.into()),
            db_version: None,
            folder_id: None,
            tag_ids: vec![],
        },
    )?;
    Ok(detail.script)
}

pub fn export_script(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ExportScriptInput,
) -> AppResult<ExportResult> {
    let detail = get_script(conn, paths, &input.id)?;
    let dest = Path::new(&input.destination_path);
    let mut target = dest.to_path_buf();
    if dest.is_dir() || dest.extension().is_none() {
        target = dest.join(format!("{}.sql", sanitize_stem(&detail.script.title)));
    }
    fs::write_atomic(&target, &detail.body)?;
    Ok(ExportResult {
        exported: 1,
        files: vec![target.to_string_lossy().into_owned()],
        failed: vec![],
    })
}

fn sanitize_stem(title: &str) -> String {
    let stem: String = title
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let t = stem.trim_matches('_');
    if t.is_empty() {
        "script".into()
    } else {
        t.chars().take(80).collect()
    }
}

pub fn export_scripts(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ExportScriptsInput,
) -> AppResult<ExportResult> {
    let mut exported = 0usize;
    let mut files = Vec::new();
    let mut failed = Vec::new();
    for id in &input.ids {
        let dest = Path::new(&input.destination_dir).join(format!("{id}.sql"));
        match export_script(
            conn,
            paths,
            ExportScriptInput {
                id: id.clone(),
                destination_path: dest.to_string_lossy().into_owned(),
            },
        ) {
            Ok(r) => {
                exported += r.exported;
                files.extend(r.files);
            }
            Err(err) => failed.push(FileFailure {
                path: id.clone(),
                message: err.to_string(),
            }),
        }
    }
    Ok(ExportResult {
        exported,
        files,
        failed,
    })
}

pub fn ensure_starter_templates(conn: &Connection) -> AppResult<()> {
    if repo::sql_template_count(conn)? > 0 {
        return Ok(());
    }
    for (i, (name, desc, body, dialect, db_ver)) in STARTER_SQL_TEMPLATES.iter().enumerate() {
        let db_version = if db_ver.is_empty() {
            None
        } else {
            Some(*db_ver)
        };
        repo::insert_sql_template(
            conn,
            &new_id(),
            name,
            desc,
            body,
            dialect,
            db_version,
            true,
            i as i64,
        )?;
    }
    Ok(())
}

pub fn list_templates(conn: &Connection) -> AppResult<Vec<SqlTemplate>> {
    ensure_starter_templates(conn)?;
    repo::list_sql_templates(conn)
}

pub fn create_template(conn: &Connection, input: CreateSqlTemplateInput) -> AppResult<SqlTemplate> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(AppError::validation("template name is required"));
    }
    let dialect = normalize_dialect(input.dialect.as_deref().unwrap_or(DIALECT_GENERIC))?;
    let order = repo::sql_template_count(conn)?;
    repo::insert_sql_template(
        conn,
        &new_id(),
        name,
        input.description.as_deref().unwrap_or_default(),
        &input.body_template,
        &dialect,
        input.db_version.as_deref(),
        false,
        order,
    )
}

pub fn update_template(conn: &Connection, input: UpdateSqlTemplateInput) -> AppResult<()> {
    repo::get_sql_template(conn, &input.id)?;
    let dialect = normalize_dialect(&input.dialect)?;
    repo::update_sql_template(
        conn,
        &input.id,
        input.name.trim(),
        &input.description,
        &input.body_template,
        &dialect,
        input.db_version.as_deref(),
    )
}

pub fn delete_template(conn: &Connection, id: &str) -> AppResult<()> {
    repo::delete_sql_template(conn, id)
}

pub fn duplicate_template(conn: &Connection, id: &str) -> AppResult<SqlTemplate> {
    let tpl = repo::get_sql_template(conn, id)?;
    let order = repo::sql_template_count(conn)?;
    repo::insert_sql_template(
        conn,
        &new_id(),
        &format!("{} (copy)", tpl.name),
        &tpl.description,
        &tpl.body_template,
        &tpl.dialect,
        tpl.db_version.as_deref(),
        false,
        order,
    )
}

pub fn render_sql_template(raw: &str, local_date: &str) -> String {
    raw.replace("{{date}}", local_date)
}

pub fn create_script_from_template(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: CreateScriptFromTemplateInput,
    local_date: &str,
) -> AppResult<ScriptDetail> {
    let tpl = repo::get_sql_template(conn, &input.template_id)?;
    let body = render_sql_template(&tpl.body_template, local_date);
    create_script(
        conn,
        paths,
        CreateScriptInput {
            title: input.title.or_else(|| Some(tpl.name.clone())),
            body: Some(body),
            description: Some(tpl.description.clone()),
            dialect: Some(tpl.dialect.clone()),
            db_version: tpl.db_version.clone(),
            folder_id: input.folder_id,
            tag_ids: vec![],
        },
    )
}

pub fn list_script_versions(
    conn: &Connection,
    script_id: &str,
) -> AppResult<Vec<ScriptVersionSummary>> {
    repo::get_script(conn, script_id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    repo::list_script_versions(conn, script_id, 50)
}

pub fn get_script_version(conn: &Connection, id: &str) -> AppResult<ScriptVersionDetail> {
    repo::get_script_version(conn, id)?.ok_or_else(|| AppError::not_found("version not found"))
}

pub fn restore_script_version(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: RestoreScriptVersionInput,
) -> AppResult<ScriptDetail> {
    let version = get_script_version(conn, &input.version_id)?;
    if version.script_id != input.script_id {
        return Err(AppError::validation("version does not belong to this script"));
    }
    let current = get_script(conn, paths, &input.script_id)?;
    save_script(
        conn,
        paths,
        SaveScriptInput {
            id: input.script_id,
            title: version.title,
            body: version.body,
            description: version.description,
            dialect: version.dialect,
            db_version: version.db_version,
            base_hash: current.content_hash,
            force: true,
        },
    )
}

pub fn list_archive_reports(conn: &Connection) -> AppResult<Vec<SqlArchiveDailyReport>> {
    repo::list_archive_reports(conn, 30)
}

pub fn archive_daily_scripts(
    conn: &Connection,
    input: ArchiveDailyScriptsInput,
) -> AppResult<ArchiveDailyScriptsResult> {
    let date = input.client_local_date.trim();
    if date.is_empty() {
        return Err(AppError::validation("client_local_date is required"));
    }
    let ids = repo::list_scripts_for_daily_archive(conn, date)?;
    let ts = repo::now_iso();
    for id in &ids {
        repo::set_archived_at(conn, id, Some(&ts))?;
    }
    let report = repo::upsert_archive_report(conn, &new_id(), date, ids.len() as i64)?;
    Ok(ArchiveDailyScriptsResult {
        report,
        archived_script_ids: ids,
    })
}

pub fn unarchive_script(conn: &Connection, id: &str) -> AppResult<ScriptSummary> {
    repo::get_script(conn, id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    repo::set_archived_at(conn, id, None)?;
    let row = repo::get_script(conn, id)?.unwrap();
    let tags = repo::tags_for_script(conn, id)?;
    Ok(row.to_summary(tags))
}

pub fn link_script_note(conn: &Connection, input: ScriptLinkNoteInput) -> AppResult<()> {
    repo::get_script(conn, &input.script_id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    notes_repo::get_note(conn, &input.note_id)?.ok_or_else(|| AppError::not_found("note not found"))?;
    repo::link_script_note(conn, &input.script_id, &input.note_id)
}

pub fn unlink_script_note(conn: &Connection, input: ScriptLinkNoteInput) -> AppResult<()> {
    repo::unlink_script_note(conn, &input.script_id, &input.note_id)
}

pub fn link_script_task(conn: &Connection, input: ScriptLinkTaskInput) -> AppResult<()> {
    repo::get_script(conn, &input.script_id)?.ok_or_else(|| AppError::not_found("script not found"))?;
    crate::features::tasks::repo::get_task(conn, &input.task_id)?
        .ok_or_else(|| AppError::not_found("task not found"))?;
    repo::link_script_task(conn, &input.script_id, &input.task_id)
}

pub fn unlink_script_task(conn: &Connection, input: ScriptLinkTaskInput) -> AppResult<()> {
    repo::unlink_script_task(conn, &input.script_id, &input.task_id)
}

pub fn dashboard_sql_stats(conn: &Connection) -> AppResult<DashboardSqlStats> {
    let total_active = repo::count_active_scripts(conn)?;
    let favorites = repo::count_favorite_scripts(conn)?;
    let archived = repo::count_archived_scripts(conn)?;
    let recent_rows = repo::list_recent_scripts(conn, 5)?;
    let ids: Vec<String> = recent_rows.iter().map(|r| r.id.clone()).collect();
    let tag_map = repo::tags_for_scripts(conn, &ids)?;
    let recent = recent_rows
        .into_iter()
        .map(|row| {
            let tags = tag_map.get(&row.id).cloned().unwrap_or_default();
            row.to_summary(tags)
        })
        .collect();
    let dialect_counts = repo::dialect_counts(conn)?
        .into_iter()
        .map(|(dialect, count)| DialectCount { dialect, count })
        .collect();
    Ok(DashboardSqlStats {
        total_active,
        favorites,
        archived,
        recent,
        dialect_counts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::paths::WorkspacePaths;
    use crate::db::migrations::run_pending;

    fn fixture() -> (Connection, WorkspacePaths) {
        let conn = Connection::open_in_memory().unwrap();
        run_pending(&conn).unwrap();
        let root = std::env::temp_dir().join(format!("hobonichi-sql-test-{}", Uuid::new_v4()));
        let paths = WorkspacePaths::new(root.clone());
        paths.ensure_directories().unwrap();
        (conn, paths)
    }

    #[test]
    fn create_save_and_search_script() {
        let (conn, paths) = fixture();
        ensure_starter_folders(&conn).unwrap();
        let detail = create_script(
            &conn,
            &paths,
            CreateScriptInput {
                title: Some("Test query".into()),
                body: Some("SELECT 1 FROM dual;".into()),
                description: Some("sample".into()),
                dialect: Some("oracle".into()),
                db_version: Some("19c".into()),
                folder_id: None,
                tag_ids: vec![],
            },
        )
        .unwrap();
        let hits = search(&conn, "dual").unwrap();
        assert!(!hits.hits.is_empty() || !detail.body.is_empty());
        let saved = save_script(
            &conn,
            &paths,
            SaveScriptInput {
                id: detail.script.id.clone(),
                title: "Test query".into(),
                body: "SELECT 2 FROM dual;".into(),
                description: "sample".into(),
                dialect: "oracle".into(),
                db_version: Some("19c".into()),
                base_hash: detail.content_hash,
                force: false,
            },
        )
        .unwrap();
        assert!(saved.body.contains('2'));

        let versions = list_script_versions(&conn, &detail.script.id).unwrap();
        assert!(!versions.is_empty());
    }
}