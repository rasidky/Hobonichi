use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::features::files::fs::{
    absolute_path_for_row, copy_atomic, dir_size_bytes, extension_from_path,
    managed_relative_path, mime_from_extension, reference_status, sha256_file,
    validate_reference_path, MODE_MANAGED, MODE_REFERENCED,
};
use crate::features::files::models::*;
use crate::features::files::repo;
use crate::features::notes::service as notes_service;
use crate::features::sql::service as sql_service;

const STARTER_FOLDERS: &[&str] = &[
    "Daily Excel Archive",
    "Database Migration",
    "Oracle Backup Logs",
    "Accounting",
    "Regulatory Reports",
    "Technical Documentation",
    "Personal Documents",
];

pub fn ensure_starter_folders(conn: &Connection) -> AppResult<()> {
    let count: i64 = conn.query_row("SELECT COUNT(1) FROM file_categories", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }
    for (i, name) in STARTER_FOLDERS.iter().enumerate() {
        let folder = FileFolder {
            id: Uuid::new_v4().to_string(),
            name: (*name).into(),
            parent_id: None,
            sort_order: i as i64,
        };
        repo::insert_folder(conn, &folder)?;
    }
    Ok(())
}

const FTS_TEXT_MAX_BYTES: usize = 32_768;

pub fn sync_index_if_needed(conn: &Connection, paths: &WorkspacePaths) -> AppResult<()> {
    let file_count: i64 = conn.query_row(
        "SELECT COUNT(1) FROM files WHERE deleted_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    let fts_count: i64 = conn
        .query_row("SELECT COUNT(1) FROM files_fts", [], |r| r.get(0))
        .unwrap_or(0);
    if file_count != fts_count {
        reindex_fts_all(conn, paths, false)?;
    }
    Ok(())
}

pub fn reindex_fts_all(
    conn: &Connection,
    paths: &WorkspacePaths,
    include_text_content: bool,
) -> AppResult<()> {
    conn.execute("DELETE FROM files_fts", [])?;
    let mut stmt = conn.prepare(
        "SELECT id, display_name, original_filename, description, file_extension, storage_mode, stored_path
         FROM files WHERE deleted_at IS NULL",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
        ))
    })?;
    for r in rows {
        let (id, dn, orig, desc, ext, mode, stored) = r?;
        let body = fts_description(paths, &desc, &ext, &mode, &stored, include_text_content)?;
        repo::fts_upsert(conn, &id, &dn, &orig, &body)?;
    }
    Ok(())
}

fn fts_description(
    paths: &WorkspacePaths,
    base_desc: &str,
    ext: &str,
    storage_mode: &str,
    stored_path: &str,
    include_text_content: bool,
) -> AppResult<String> {
    let mut desc = base_desc.trim().to_string();
    if !include_text_content || !is_text_index_ext(ext) {
        return Ok(desc);
    }
    let Ok(path) = absolute_path_for_row(&paths.root, storage_mode, stored_path) else {
        return Ok(desc);
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return Ok(desc);
    };
    if bytes.len() > FTS_TEXT_MAX_BYTES {
        return Ok(desc);
    }
    let excerpt = String::from_utf8_lossy(&bytes).trim().to_string();
    if excerpt.is_empty() {
        return Ok(desc);
    }
    if !desc.is_empty() {
        desc.push(' ');
    }
    desc.push_str(&excerpt);
    Ok(desc)
}

fn is_text_index_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "txt" | "json" | "xml" | "yaml" | "yml" | "csv" | "log" | "sql"
            | "html" | "htm" | "ts" | "js" | "rs" | "vue" | "css" | "toml"
    )
}

pub fn list_folders(conn: &Connection) -> AppResult<Vec<FileFolder>> {
    ensure_starter_folders(conn)?;
    repo::list_folders(conn)
}

pub fn create_folder(conn: &Connection, input: CreateFolderInput) -> AppResult<FileFolder> {
    let folder = FileFolder {
        id: Uuid::new_v4().to_string(),
        name: input.name.trim().into(),
        parent_id: input.parent_id,
        sort_order: 0,
    };
    repo::insert_folder(conn, &folder)?;
    Ok(folder)
}

pub fn rename_folder(conn: &Connection, input: RenameFolderInput) -> AppResult<FileFolder> {
    repo::rename_folder(conn, &input.id, input.name.trim())?;
    repo::list_folders(conn)?
        .into_iter()
        .find(|f| f.id == input.id)
        .ok_or_else(|| AppError::not_found("folder not found"))
}

pub fn delete_folder(conn: &Connection, id: &str) -> AppResult<()> {
    repo::delete_folder(conn, id)
}

fn summarize_rows(conn: &Connection, rows: Vec<repo::FileRow>) -> AppResult<Vec<FileSummary>> {
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let tag_map = repo::tags_for_files(conn, &ids)?;
    Ok(rows
        .iter()
        .map(|r| {
            repo::to_summary(
                r,
                tag_map.get(&r.id).cloned().unwrap_or_default(),
            )
        })
        .collect())
}

pub fn list_files(conn: &Connection, input: ListFilesInput) -> AppResult<Vec<FileSummary>> {
    let rows = repo::list_files(conn, input)?;
    summarize_rows(conn, rows)
}

pub fn get_file(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<FileDetail> {
    let row = repo::get_file(conn, id)?;
    let summary = single_summary(conn, &row)?;
    let abs = absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path)?;
    if row.storage_mode == MODE_REFERENCED {
        let status = reference_status(&abs);
        if row.ref_status.as_deref() != Some(status) {
            repo::set_ref_status(conn, &row.id, Some(status))?;
        }
    }
    let linked_notes = repo::list_linked_notes(conn, id)?;
    let linked_tasks = repo::list_linked_tasks(conn, id)?;
    let linked_scripts = repo::list_linked_scripts(conn, id)?;
    Ok(FileDetail {
        file: summary,
        absolute_path: abs.display().to_string(),
        linked_notes,
        linked_tasks,
        linked_scripts,
    })
}

fn single_summary(conn: &Connection, row: &repo::FileRow) -> AppResult<FileSummary> {
    let tags = repo::tags_for_files(conn, &[row.id.clone()])?
        .remove(&row.id)
        .unwrap_or_default();
    Ok(repo::to_summary(row, tags))
}

pub fn update_file(conn: &Connection, input: UpdateFileInput) -> AppResult<FileSummary> {
    let row = repo::get_file(conn, &input.id)?;
    let display_name = input
        .display_name
        .unwrap_or(row.display_name)
        .trim()
        .to_string();
    if display_name.is_empty() {
        return Err(AppError::validation("display name cannot be empty"));
    }
    let description = input.description.unwrap_or(row.description);
    let category_id = input
        .folder_id
        .unwrap_or(row.category_id);
    let project_id = input.project_id.unwrap_or(row.project_id);
    let archive_date = input.archive_date.unwrap_or(row.archive_date);
    let reporting_date = input.reporting_date.unwrap_or(row.reporting_date);
    repo::update_metadata(
        conn,
        &input.id,
        &display_name,
        &description,
        category_id.as_deref(),
        project_id.as_deref(),
        archive_date.as_deref(),
        reporting_date.as_deref(),
        input.sort_order,
        &repo::now_iso(),
    )?;
    repo::fts_upsert(
        conn,
        &input.id,
        &display_name,
        &row.original_filename,
        &description,
    )?;
    single_summary(conn, &repo::get_file(conn, &input.id)?)
}

pub fn move_file(conn: &Connection, input: MoveFileInput) -> AppResult<FileSummary> {
    let row = repo::get_file(conn, &input.id)?;
    repo::update_metadata(
        conn,
        &input.id,
        &row.display_name,
        &row.description,
        input.folder_id.as_deref(),
        row.project_id.as_deref(),
        row.archive_date.as_deref(),
        row.reporting_date.as_deref(),
        None,
        &repo::now_iso(),
    )?;
    single_summary(conn, &repo::get_file(conn, &input.id)?)
}

pub fn set_flags(conn: &Connection, input: FileFlagsInput) -> AppResult<FileSummary> {
    let row = repo::get_file(conn, &input.id)?;
    let fav = input.is_favorite.unwrap_or(row.is_favorite);
    let pin = input.is_pinned.unwrap_or(row.is_pinned);
    repo::set_flags(conn, &input.id, fav, pin)?;
    single_summary(conn, &repo::get_file(conn, &input.id)?)
}

pub fn set_tags(conn: &Connection, input: SetFileTagsInput) -> AppResult<FileSummary> {
    repo::set_file_tags(conn, &input.file_id, &input.tag_ids)?;
    repo::refresh_tag_counts(conn)?;
    single_summary(conn, &repo::get_file(conn, &input.file_id)?)
}

pub fn trash_file(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_deleted_at(conn, id, Some(&repo::now_iso()))
}

pub fn restore_file(conn: &Connection, id: &str) -> AppResult<FileSummary> {
    repo::set_deleted_at(conn, id, None)?;
    single_summary(conn, &repo::get_file(conn, id)?)
}

pub fn purge_file(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<()> {
    let row = repo::get_file(conn, id)?;
    if row.storage_mode == MODE_MANAGED {
        if let Ok(path) = absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path) {
            let _ = fs::remove_file(path);
        }
    }
    repo::delete_file_row(conn, id)
}

pub fn duplicate_file(
    conn: &Connection,
    paths: &WorkspacePaths,
    id: &str,
) -> AppResult<FileSummary> {
    let row = repo::get_file(conn, id)?;
  let source = absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path)?;
    let item = import_one(
        conn,
        paths,
        &source,
        ImportFilesInput {
            paths: vec![source.display().to_string()],
            storage_mode: MODE_MANAGED.into(),
            folder_id: row.category_id.clone(),
            project_id: row.project_id.clone(),
            archive_date: row.archive_date.clone(),
            reporting_date: row.reporting_date.clone(),
            on_duplicate: DUPLICATE_KEEP_BOTH.into(),
            link_as_note: false,
            link_as_sql: false,
        },
    )?;
    item.file.ok_or_else(|| AppError::msg("duplicate failed"))
}

pub fn import_files(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ImportFilesInput,
) -> AppResult<ImportFilesResult> {
    let mut items = Vec::new();
    let mut failed = Vec::new();
    for p in input.paths.clone() {
        match import_one(conn, paths, Path::new(&p), input.clone()) {
            Ok(item) => items.push(item),
            Err(err) => failed.push(FileFailure {
                path: p,
                message: err.to_string(),
            }),
        }
    }
    Ok(ImportFilesResult { items, failed })
}

pub fn import_directory(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ImportDirectoryInput,
) -> AppResult<ImportFilesResult> {
    let dir = Path::new(&input.directory);
    if !dir.is_dir() {
        return Err(AppError::validation("directory path is not a folder"));
    }
    let mut files = Vec::new();
    collect_files(dir, &mut files)?;
    let import = ImportFilesInput {
        paths: files.iter().map(|p| p.display().to_string()).collect(),
        storage_mode: input.storage_mode,
        folder_id: input.folder_id,
        project_id: input.project_id,
        archive_date: input.archive_date,
        reporting_date: input.reporting_date,
        on_duplicate: input.on_duplicate,
        link_as_note: false,
        link_as_sql: false,
    };
    import_files(conn, paths, import)
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> AppResult<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let ftype = entry.file_type()?;
        if ftype.is_symlink() {
            continue;
        }
        if ftype.is_dir() {
            collect_files(&path, out)?;
        } else if ftype.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

fn import_one(
    conn: &Connection,
    paths: &WorkspacePaths,
    source: &Path,
    input: ImportFilesInput,
) -> AppResult<ImportItemResult> {
    if !source.is_absolute() {
        return Err(AppError::validation("import path must be absolute"));
    }
    if !source.is_file() {
        return Err(AppError::validation(format!("{} is not a file", source.display())));
    }

    let ext = extension_from_path(source);
    let ext_lower = ext.trim_start_matches('.');

    if input.link_as_note && matches!(ext_lower, "md" | "markdown" | "txt") {
        let summary = notes_service::import_markdown(conn, paths, &[source.display().to_string()])?
            .imported
            .into_iter()
            .next();
        return Ok(ImportItemResult {
            file: None,
            skipped: false,
            linked_existing_id: None,
            path: source.display().to_string(),
            message: summary.map(|n| format!("Imported as note “{}”", n.title)),
        });
    }
    if input.link_as_sql && ext_lower == "sql" {
        let summary = sql_service::import_sql_files(conn, paths, vec![source.display().to_string()])?
            .imported
            .into_iter()
            .next();
        return Ok(ImportItemResult {
            file: None,
            skipped: false,
            linked_existing_id: None,
            path: source.display().to_string(),
            message: summary.map(|s| format!("Imported as SQL script “{}”", s.title)),
        });
    }

    let hash = sha256_file(source)?;
    if let Some(existing) = repo::find_by_hash(conn, &hash)? {
        match input.on_duplicate.as_str() {
            DUPLICATE_LINK => {
                return Ok(ImportItemResult {
                    file: Some(single_summary(conn, &existing)?),
                    skipped: true,
                    linked_existing_id: Some(existing.id),
                    path: source.display().to_string(),
                    message: Some("Linked to existing identical file".into()),
                });
            }
            DUPLICATE_SKIP => {
                return Ok(ImportItemResult {
                    file: None,
                    skipped: true,
                    linked_existing_id: Some(existing.id),
                    path: source.display().to_string(),
                    message: Some("Skipped duplicate content".into()),
                });
            }
            _ => {}
        }
    }

    let mode = normalize_storage_mode(&input.storage_mode)?;
    let id = Uuid::new_v4().to_string();
    let original = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file")
        .to_string();
    let now = repo::now_iso();
    let meta = fs::metadata(source)?;
    let size = meta.len() as i64;

    let (stored_path, ref_status) = if mode == MODE_REFERENCED {
        let abs = validate_reference_path(source)?;
        let status = reference_status(&abs);
        (abs.display().to_string(), Some(status.to_string()))
    } else {
        let relative = managed_relative_path(&id, &ext);
        let dest = paths.root.join(&relative);
        copy_atomic(source, &dest)?;
        (relative, None)
    };

    let mime = mime_from_extension(&ext).map(|s| s.to_string());
    let display = original.clone();
    let row = repo::FileRow {
        id: id.clone(),
        display_name: display.clone(),
        original_filename: original,
        file_extension: ext,
        mime_type: mime,
        size_bytes: Some(size),
        storage_mode: mode,
        category_id: input.folder_id,
        project_id: input.project_id,
        is_favorite: false,
        is_pinned: false,
        created_at: now.clone(),
        updated_at: now.clone(),
        imported_at: Some(now),
        archive_date: input.archive_date,
        reporting_date: input.reporting_date,
        description: String::new(),
        ref_status,
        content_hash: hash,
        stored_path,
        deleted_at: None,
    };
    repo::insert_file(conn, &row)?;
    repo::fts_upsert(conn, &id, &display, &row.original_filename, "")?;
    Ok(ImportItemResult {
        file: Some(single_summary(conn, &row)?),
        skipped: false,
        linked_existing_id: None,
        path: source.display().to_string(),
        message: None,
    })
}

fn normalize_storage_mode(raw: &str) -> AppResult<String> {
    match raw {
        MODE_MANAGED | MODE_REFERENCED => Ok(raw.into()),
        _ => Err(AppError::validation(format!(
            "storage mode must be '{MODE_MANAGED}' or '{MODE_REFERENCED}'"
        ))),
    }
}

pub fn search(conn: &Connection, query: &str) -> AppResult<SearchResult> {
    let hits = repo::search_files(conn, query, 100)?;
    Ok(SearchResult {
        hits,
        query: query.to_string(),
    })
}

pub fn export_file(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ExportFileInput,
) -> AppResult<ExportResult> {
    let row = repo::get_file(conn, &input.id)?;
    let source = absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path)?;
    let dest = Path::new(&input.destination_path);
    if !dest.is_absolute() {
        return Err(AppError::validation("destination must be absolute"));
    }
    if dest.exists() {
        return Err(AppError::conflict("destination already exists"));
    }
    fs::copy(&source, dest)?;
    Ok(ExportResult {
        exported: 1,
        files: vec![dest.display().to_string()],
        failed: vec![],
    })
}

pub fn export_files(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: ExportFilesInput,
) -> AppResult<ExportResult> {
    let mut exported = 0usize;
    let mut files = Vec::new();
    let mut failed = Vec::new();
    let dest_dir = Path::new(&input.destination_dir);
    if !dest_dir.is_absolute() {
        return Err(AppError::validation("destination directory must be absolute"));
    }
    fs::create_dir_all(dest_dir)?;
    for id in input.ids {
        match repo::get_file(conn, &id) {
            Ok(row) => {
                let source = match absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path)
                {
                    Ok(p) => p,
                    Err(e) => {
                        failed.push(FileFailure {
                            path: id.clone(),
                            message: e.to_string(),
                        });
                        continue;
                    }
                };
                let name = row.original_filename.clone();
                let target = dest_dir.join(&name);
                if target.exists() {
                    failed.push(FileFailure {
                        path: id,
                        message: format!("{} already exists in destination", name),
                    });
                    continue;
                }
                if let Err(e) = fs::copy(&source, &target) {
                    failed.push(FileFailure {
                        path: id,
                        message: e.to_string(),
                    });
                } else {
                    exported += 1;
                    files.push(target.display().to_string());
                }
            }
            Err(e) => failed.push(FileFailure {
                path: id,
                message: e.to_string(),
            }),
        }
    }
    Ok(ExportResult {
        exported,
        files,
        failed,
    })
}

pub fn resolve_path(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<String> {
    let row = repo::get_file(conn, id)?;
    let abs = absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path)?;
    Ok(abs.display().to_string())
}

pub fn refresh_references(conn: &Connection, paths: &WorkspacePaths) -> AppResult<usize> {
    let rows = repo::list_files(
        conn,
        ListFilesInput {
            storage_mode: Some(MODE_REFERENCED.into()),
            ..Default::default()
        },
    )?;
    let mut updated = 0usize;
    for row in rows {
        let path = PathBuf::from(&row.stored_path);
        let status = reference_status(&path);
        if row.ref_status.as_deref() != Some(status) {
            repo::set_ref_status(conn, &row.id, Some(status))?;
            updated += 1;
        }
        let _ = paths;
    }
    Ok(updated)
}

const MAX_PREVIEW_BINARY: u64 = 8 * 1024 * 1024;
const MAX_PREVIEW_TEXT: usize = 256 * 1024;

fn preview_kind(ext: &str) -> &'static str {
    match ext.trim().trim_start_matches('.').to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" => "image",
        "pdf" => "pdf",
        "txt" | "md" | "markdown" | "json" | "csv" | "log" | "xml" | "yaml" | "yml" | "sql"
        | "html" | "htm" | "ts" | "js" | "rs" | "vue" | "css" | "toml" => "text",
        "xlsx" | "xls" | "xlsm" => "spreadsheet",
        _ => "unsupported",
    }
}

fn preview_mime(ext: &str) -> Option<String> {
    mime_from_extension(ext).map(|s| s.to_string())
}

pub fn file_preview(conn: &Connection, paths: &WorkspacePaths, id: &str) -> AppResult<FilePreview> {
    let row = repo::get_file(conn, id)?;
    if row.deleted_at.is_some() {
        return Err(AppError::forbidden("cannot preview a trashed file"));
    }
    let ext = row.file_extension.as_str();
    let kind = preview_kind(ext);
    let abs = absolute_path_for_row(&paths.root, &row.storage_mode, &row.stored_path)?;
    if !abs.is_file() {
        return Ok(FilePreview {
            kind: "unsupported".into(),
            mime_type: row.mime_type.clone().or_else(|| preview_mime(ext)),
            text: Some("File is not available on disk.".into()),
            data_base64: None,
            too_large: false,
        });
    }
    let meta = fs::metadata(&abs)?;
    let size = meta.len();
    let mime_type = row.mime_type.clone().or_else(|| preview_mime(ext));

    match kind {
        "text" => {
            if size as usize > MAX_PREVIEW_TEXT {
                return Ok(FilePreview {
                    kind: kind.into(),
                    mime_type,
                    text: None,
                    data_base64: None,
                    too_large: true,
                });
            }
            let bytes = fs::read(&abs)?;
            let text = String::from_utf8_lossy(&bytes).into_owned();
            Ok(FilePreview {
                kind: kind.into(),
                mime_type,
                text: Some(text),
                data_base64: None,
                too_large: false,
            })
        }
        "image" | "pdf" => {
            if size > MAX_PREVIEW_BINARY {
                return Ok(FilePreview {
                    kind: kind.into(),
                    mime_type,
                    text: None,
                    data_base64: None,
                    too_large: true,
                });
            }
            let bytes = fs::read(&abs)?;
            use base64::Engine;
            let data_base64 = base64::engine::general_purpose::STANDARD.encode(bytes);
            Ok(FilePreview {
                kind: kind.into(),
                mime_type,
                text: None,
                data_base64: Some(data_base64),
                too_large: false,
            })
        }
        "spreadsheet" => Ok(FilePreview {
            kind: kind.into(),
            mime_type,
            text: Some("Spreadsheet preview is not available in-app. Open with the default application.".into()),
            data_base64: None,
            too_large: false,
        }),
        _ => Ok(FilePreview {
            kind: "unsupported".into(),
            mime_type,
            text: Some("No in-app preview for this file type. Use Open with default app.".into()),
            data_base64: None,
            too_large: false,
        }),
    }
}

pub fn link_file_note(conn: &Connection, input: FileLinkNoteInput) -> AppResult<()> {
    repo::get_file(conn, &input.file_id)?;
    crate::features::notes::repo::get_note(conn, &input.note_id)?
        .ok_or_else(|| AppError::not_found("note not found"))?;
    repo::link_file_note(conn, &input.file_id, &input.note_id)
}

pub fn unlink_file_note(conn: &Connection, input: FileLinkNoteInput) -> AppResult<()> {
    repo::unlink_file_note(conn, &input.file_id, &input.note_id)
}

pub fn link_file_task(conn: &Connection, input: FileLinkTaskInput) -> AppResult<()> {
    repo::get_file(conn, &input.file_id)?;
    crate::features::tasks::repo::get_task(conn, &input.task_id)?
        .ok_or_else(|| AppError::not_found("task not found"))?;
    repo::link_file_task(conn, &input.file_id, &input.task_id)
}

pub fn unlink_file_task(conn: &Connection, input: FileLinkTaskInput) -> AppResult<()> {
    repo::unlink_file_task(conn, &input.file_id, &input.task_id)
}

pub fn link_file_script(conn: &Connection, input: FileLinkScriptInput) -> AppResult<()> {
    repo::get_file(conn, &input.file_id)?;
    crate::features::sql::repo::get_script(conn, &input.script_id)?
        .ok_or_else(|| AppError::not_found("script not found"))?;
    repo::link_file_script(conn, &input.file_id, &input.script_id)
}

pub fn unlink_file_script(conn: &Connection, input: FileLinkScriptInput) -> AppResult<()> {
    repo::unlink_file_script(conn, &input.file_id, &input.script_id)
}

pub fn dashboard_file_stats(conn: &Connection, paths: &WorkspacePaths) -> AppResult<DashboardFileStats> {
    let total_active = repo::count_active_files(conn)?;
    let favorites = repo::count_favorite_files(conn)?;
    let trash_count = repo::count_trash_files(conn)?;
    let broken_refs = repo::count_broken_refs(conn)?;
    let managed_bytes_total = repo::sum_managed_bytes(conn)?;
    let attachments_dir_bytes = dir_size_bytes(&paths.attachments)?;
    let recent_rows = repo::list_recent_files(conn, 5)?;
    let ids: Vec<String> = recent_rows.iter().map(|r| r.id.clone()).collect();
    let tag_map = repo::tags_for_files(conn, &ids)?;
    let recent = recent_rows
        .into_iter()
        .map(|row| {
            let tags = tag_map.get(&row.id).cloned().unwrap_or_default();
            repo::to_summary(&row, tags)
        })
        .collect();
    let extension_counts = repo::extension_counts(conn, 8)?
        .into_iter()
        .map(|(extension, count)| ExtensionCount { extension, count })
        .collect();
    Ok(DashboardFileStats {
        total_active,
        favorites,
        trash_count,
        broken_refs,
        managed_bytes_total,
        attachments_dir_bytes,
        recent,
        extension_counts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::paths::WorkspacePaths;
    use rusqlite::Connection;

    fn fixture(name: &str) -> (Connection, WorkspacePaths) {
        let root = std::env::temp_dir().join(format!("hobonichi-files-test-{name}"));
        let _ = fs::remove_dir_all(&root);
        let paths = WorkspacePaths::new(root.clone());
        paths.ensure_directories().unwrap();
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
        crate::db::migrations::run_pending(&conn).unwrap();
        (conn, paths)
    }

    #[test]
    fn import_managed_and_detect_duplicate() {
        let (conn, paths) = fixture("dup");
        let src = paths.root.join("external.dat");
        fs::write(&src, b"same-bytes").unwrap();

        let input = ImportFilesInput {
            paths: vec![src.display().to_string()],
            storage_mode: MODE_MANAGED.into(),
            folder_id: None,
            project_id: None,
            archive_date: None,
            reporting_date: None,
            on_duplicate: DUPLICATE_SKIP.into(),
            link_as_note: false,
            link_as_sql: false,
        };
        let first = import_files(&conn, &paths, input.clone()).unwrap();
        assert_eq!(first.items.len(), 1);
        assert!(first.items[0].file.is_some());

        let second = import_files(&conn, &paths, input).unwrap();
        assert!(second.items[0].skipped);
    }
}