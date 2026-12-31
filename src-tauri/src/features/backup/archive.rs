use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::core::error::{AppError, AppResult};
use crate::features::backup::crypto::{decrypt_file, is_encrypted_archive};
use crate::features::backup::manifest::{BackupManifest, ManifestFileEntry, MANIFEST_NAME};
use crate::features::files::fs::{sha256_file, sha256_hex_bytes};

fn sha256_bytes(data: &[u8]) -> String {
    sha256_hex_bytes(data)
}

/// Reject ZIP paths that escape the destination root.
pub fn safe_join_extract(base: &Path, entry_path: &str) -> AppResult<PathBuf> {
    let entry_path = entry_path.replace('\\', "/");
    if entry_path.contains("..") {
        return Err(AppError::validation(format!(
            "unsafe archive path: {entry_path}"
        )));
    }
    for component in Path::new(&entry_path).components() {
        if matches!(component, Component::ParentDir | Component::CurDir) {
            return Err(AppError::validation(format!(
                "unsafe archive path: {entry_path}"
            )));
        }
    }
    let out = base.join(entry_path);
    let base_canon = base.canonicalize().unwrap_or_else(|_| base.to_path_buf());
    let out_canon = if out.exists() {
        out.canonicalize().unwrap_or(out.clone())
    } else {
        out.clone()
    };
    if !out_canon.starts_with(&base_canon) && !out.starts_with(base) {
        return Err(AppError::validation(format!(
            "archive path traversal blocked: {entry_path}"
        )));
    }
    Ok(out)
}

pub fn collect_managed_files(
    roots: &[(&str, &Path)],
    cancel: &std::sync::atomic::AtomicBool,
) -> AppResult<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    for (prefix, root) in roots {
        if !root.is_dir() {
            continue;
        }
        for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(AppError::msg("backup cancelled"));
            }
            if !entry.file_type().is_file() {
                continue;
            }
            let rel = entry
                .path()
                .strip_prefix(root)
                .map_err(|_| AppError::msg("path prefix error"))?;
            let rel_posix = rel.to_string_lossy().replace('\\', "/");
            let zip_path = format!("files/{prefix}/{rel_posix}");
            if zip_path.contains("..") {
                continue;
            }
            // Do not nest prior backup archives.
            let lower = entry.path().to_string_lossy().to_lowercase();
            if lower.ends_with(".zip") && lower.contains("myhobonichi-backup") {
                continue;
            }
            out.push((zip_path, entry.path().to_path_buf()));
        }
    }
    Ok(out)
}

pub fn build_zip(
    archive_path: &Path,
    manifest: &mut BackupManifest,
    database_path: &Path,
    workspace_settings_json: &[u8],
    ui_preferences_json: Option<&[u8]>,
    managed: &[(String, PathBuf)],
    cancel: &std::sync::atomic::AtomicBool,
) -> AppResult<()> {
    let parent = archive_path
        .parent()
        .ok_or_else(|| AppError::msg("invalid archive path"))?;
    std::fs::create_dir_all(parent)?;
    let tmp = archive_path.with_extension("zip.part");
    if tmp.exists() {
        std::fs::remove_file(&tmp)?;
    }

    let file = File::create(&tmp)?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o644);

    let mut entries: Vec<ManifestFileEntry> = Vec::new();
    let mut bytes_done: u64 = 0;

    // Database snapshot
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(AppError::msg("backup cancelled"));
    }
    let db_zip_path = "database/hobonichi.db".to_string();
    let db_hash = sha256_file(database_path)?;
    let db_size = std::fs::metadata(database_path)?.len();
    zip.start_file(&db_zip_path, opts)?;
    let mut db_file = File::open(database_path)?;
    std::io::copy(&mut db_file, &mut zip)?;
    entries.push(ManifestFileEntry {
        path: db_zip_path.clone(),
        size: db_size,
        sha256: db_hash,
    });
    bytes_done += db_size;

  // Workspace settings export
    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(AppError::msg("backup cancelled"));
    }
    let settings_path = "meta/workspace_settings.json".to_string();
    let settings_hash = sha256_bytes(workspace_settings_json);
    let settings_size = workspace_settings_json.len() as u64;
    zip.start_file(&settings_path, opts)?;
    zip.write_all(workspace_settings_json)?;
    entries.push(ManifestFileEntry {
        path: settings_path,
        size: settings_size,
        sha256: settings_hash,
    });
    bytes_done += settings_size;

    if let Some(ui_json) = ui_preferences_json {
        let ui_path = "meta/ui_preferences.json".to_string();
        let ui_hash = sha256_bytes(ui_json);
        let ui_size = ui_json.len() as u64;
        zip.start_file(&ui_path, opts)?;
        zip.write_all(ui_json)?;
        entries.push(ManifestFileEntry {
            path: ui_path,
            size: ui_size,
            sha256: ui_hash,
        });
        bytes_done += ui_size;
    }

    for (zip_path, source) in managed {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(AppError::msg("backup cancelled"));
        }
        let size = std::fs::metadata(source)?.len();
        let hash = sha256_file(source)?;
        zip.start_file(zip_path, opts)?;
        let mut src = File::open(source)?;
        std::io::copy(&mut src, &mut zip)?;
        entries.push(ManifestFileEntry {
            path: zip_path.clone(),
            size,
            sha256: hash,
        });
        bytes_done += size;
    }

    manifest.files = entries;
    manifest.completion_status = "complete".to_string();
    let manifest_bytes = serde_json::to_vec_pretty(manifest)?;
    zip.start_file(MANIFEST_NAME, opts)?;
    zip.write_all(&manifest_bytes)?;

    zip.finish()?;
    std::fs::rename(&tmp, archive_path)?;
    let _ = bytes_done;
    Ok(())
}

fn read_manifest_from_plain_zip(archive_path: &Path) -> AppResult<BackupManifest> {
    let file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(file)?;
    let mut manifest_file = archive.by_name(MANIFEST_NAME)?;
    let mut buf = String::new();
    manifest_file.read_to_string(&mut buf)?;
    let manifest: BackupManifest = serde_json::from_str(&buf)
        .map_err(|e| AppError::msg(format!("invalid backup manifest: {e}")))?;
    Ok(manifest)
}

fn read_manifest_from_sidecar(archive_path: &Path) -> AppResult<BackupManifest> {
    let sidecar = archive_path.with_extension("zip.meta.json");
    let raw = std::fs::read_to_string(&sidecar)?;
    let manifest: BackupManifest = serde_json::from_str(&raw)
        .map_err(|e| AppError::msg(format!("invalid backup sidecar manifest: {e}")))?;
    Ok(manifest)
}

/// Plain ZIP, or encrypted archive with optional password (decrypts to a temp file when needed).
pub fn read_manifest_for_archive(
    archive_path: &Path,
    password: Option<&str>,
) -> AppResult<BackupManifest> {
    if is_encrypted_archive(archive_path) {
        if let Some(pwd) = password {
            let tmp = archive_path.with_extension("zip.decrypt.tmp");
            let _ = std::fs::remove_file(&tmp);
            decrypt_file(archive_path, &tmp, pwd)?;
            let manifest = read_manifest_from_plain_zip(&tmp);
            let _ = std::fs::remove_file(&tmp);
            return manifest;
        }
        if archive_path.with_extension("zip.meta.json").is_file() {
            return read_manifest_from_sidecar(archive_path);
        }
        return Err(AppError::validation(
            "password required for encrypted backup",
        ));
    }
    read_manifest_from_plain_zip(archive_path)
}

pub fn read_manifest_from_archive(archive_path: &Path) -> AppResult<BackupManifest> {
    read_manifest_for_archive(archive_path, None)
}

fn path_allowed_in_scope(entry_path: &str, include_paths: Option<&[String]>) -> bool {
    let Some(allowed) = include_paths else {
        return true;
    };
    allowed.iter().any(|p| entry_path == p || entry_path.starts_with(&format!("{p}/")))
}

/// Returns a temp plain ZIP path when the source was encrypted; caller should delete it.
pub fn open_plain_archive<'a>(
    archive_path: &'a Path,
    password: Option<&str>,
    staging_dir: &Path,
) -> AppResult<std::path::PathBuf> {
    if !is_encrypted_archive(archive_path) {
        return Ok(archive_path.to_path_buf());
    }
    let pwd = password.ok_or_else(|| {
        AppError::validation("password required for encrypted backup")
    })?;
    std::fs::create_dir_all(staging_dir)?;
    let tmp = staging_dir.join(
        archive_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("backup.zip"),
    );
    let tmp = tmp.with_extension("plain.zip");
    if tmp.exists() {
        std::fs::remove_file(&tmp)?;
    }
    decrypt_file(archive_path, &tmp, pwd)?;
    Ok(tmp)
}

pub fn extract_archive_to(
    archive_path: &Path,
    dest_dir: &Path,
    cancel: &std::sync::atomic::AtomicBool,
) -> AppResult<()> {
    extract_archive_to_filtered(archive_path, dest_dir, cancel, None)
}

pub fn extract_archive_to_filtered(
    archive_path: &Path,
    dest_dir: &Path,
    cancel: &std::sync::atomic::AtomicBool,
    include_paths: Option<&[String]>,
) -> AppResult<()> {
    std::fs::create_dir_all(dest_dir)?;
    let file = File::open(archive_path)?;
    let mut archive = ZipArchive::new(file)?;
    const MAX_UNCOMPRESSED: u64 = 8 * 1024 * 1024 * 1024;
    let mut total: u64 = 0;
    for i in 0..archive.len() {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(AppError::msg("restore cancelled"));
        }
        let mut file = archive.by_index(i)?;
        let name = file.name().to_string();
        if include_paths.is_some() && name != MANIFEST_NAME && !path_allowed_in_scope(&name, include_paths) {
            continue;
        }
        let out_path = safe_join_extract(dest_dir, file.name())?;
        total += file.size();
        if total > MAX_UNCOMPRESSED {
            return Err(AppError::validation(
                "archive exceeds maximum expanded size",
            ));
        }
        if file.name().ends_with('/') {
            std::fs::create_dir_all(&out_path)?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut outfile = File::create(&out_path)?;
        std::io::copy(&mut file, &mut outfile)?;
    }
    Ok(())
}