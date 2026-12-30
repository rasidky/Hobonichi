use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::core::error::{AppError, AppResult};

pub const MAX_IMPORT_BYTES: u64 = 512 * 1024 * 1024;

pub const MODE_MANAGED: &str = "managed";
pub const MODE_REFERENCED: &str = "referenced";

pub const REF_OK: &str = "ok";
pub const REF_MISSING: &str = "missing";
pub const REF_UNAVAILABLE: &str = "unavailable";

/// Managed vault file name: `<uuid><extension>` (extension includes leading dot when present).
pub fn managed_file_name(id: &str, extension: &str) -> String {
    let ext = sanitize_extension(extension);
    format!("{id}{ext}")
}

pub fn sanitize_extension(ext: &str) -> String {
    let mut out = String::new();
    let slice = ext.trim();
    if slice.is_empty() {
        return out;
    }
    if slice.starts_with('.') {
        out.push('.');
    }
    for ch in slice.trim_start_matches('.').chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        }
    }
    if out == "." {
        String::new()
    } else {
        out
    }
}

pub fn extension_from_path(path: &Path) -> String {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .map(|e| sanitize_extension(&e))
        .unwrap_or_default()
}

pub fn mime_from_extension(ext: &str) -> Option<&'static str> {
    let e = ext.trim_start_matches('.').to_ascii_lowercase();
    match e.as_str() {
        "pdf" => Some("application/pdf"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "webp" => Some("image/webp"),
        "csv" => Some("text/csv"),
        "txt" | "log" => Some("text/plain"),
        "md" | "markdown" => Some("text/markdown"),
        "sql" => Some("application/sql"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "xls" => Some("application/vnd.ms-excel"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "zip" => Some("application/zip"),
        "7z" => Some("application/x-7z-compressed"),
        _ => None,
    }
}

pub fn sha256_hex_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hex_digest(&hasher.finalize())
}

pub fn sha256_file(path: &Path) -> AppResult<String> {
    let meta = fs::metadata(path).map_err(|e| AppError::not_found(format!("{path:?}: {e}")))?;
    if !meta.is_file() {
        return Err(AppError::validation(format!("{} is not a file", path.display())));
    }
    if meta.len() > MAX_IMPORT_BYTES {
        return Err(AppError::validation(format!(
            "'{}' exceeds the {} MB import limit",
            path.display(),
            MAX_IMPORT_BYTES / (1024 * 1024)
        )));
    }
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65_536];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex_digest(&hasher.finalize()))
}

fn hex_digest(digest: &[u8]) -> String {
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Relative path under workspace root for a managed attachment.
pub fn managed_relative_path(id: &str, extension: &str) -> String {
    format!(
        "{}/{}",
        crate::core::paths::ATTACHMENTS_DIR,
        managed_file_name(id, extension)
    )
}

pub fn resolve_managed_path(workspace_root: &Path, relative: &str) -> AppResult<PathBuf> {
    validate_relative_storage_path(relative)?;
    let joined = workspace_root.join(relative);
    let canonical = joined.canonicalize().unwrap_or(joined.clone());
    let root = workspace_root
        .canonicalize()
        .unwrap_or_else(|_| workspace_root.to_path_buf());
    if !canonical.starts_with(&root) {
        return Err(AppError::forbidden("managed path escapes workspace"));
    }
    Ok(canonical)
}

pub fn validate_relative_storage_path(relative: &str) -> AppResult<()> {
    if relative.is_empty()
        || relative.contains('\0')
        || relative.contains("..")
        || Path::new(relative).is_absolute()
    {
        return Err(AppError::forbidden(format!(
            "invalid storage path '{relative}'"
        )));
    }
    Ok(())
}

pub fn validate_reference_path(path: &Path) -> AppResult<PathBuf> {
    if !path.is_absolute() {
        return Err(AppError::validation("reference path must be absolute"));
    }
    if path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(AppError::forbidden("reference path may not contain '..'"));
    }
    let meta = fs::symlink_metadata(path);
    if let Ok(m) = &meta {
        if m.file_type().is_symlink() {
            return Err(AppError::validation(
                "symbolic links cannot be referenced; use the real file path",
            ));
        }
    }
    Ok(path.to_path_buf())
}

pub fn reference_status(path: &Path) -> &'static str {
    match fs::metadata(path) {
        Ok(m) if m.is_file() => REF_OK,
        Ok(_) => REF_UNAVAILABLE,
        Err(_) => REF_MISSING,
    }
}

/// Copy source → dest atomically when possible (same directory temp + rename).
pub fn copy_atomic(source: &Path, dest: &Path) -> AppResult<()> {
    let parent = dest
        .parent()
        .ok_or_else(|| AppError::validation("destination has no parent"))?;
    fs::create_dir_all(parent)?;
    let name = dest
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| AppError::validation("destination has no file name"))?;
    let tmp = parent.join(format!(".{name}.import.tmp"));
    fs::copy(source, &tmp)?;
    if let Err(err) = fs::rename(&tmp, dest) {
        let _ = fs::remove_file(&tmp);
        return Err(AppError::Io(err));
    }
    Ok(())
}

pub fn absolute_path_for_row(
    workspace_root: &Path,
    storage_mode: &str,
    stored_path: &str,
) -> AppResult<PathBuf> {
    if storage_mode == MODE_REFERENCED {
        Ok(PathBuf::from(stored_path))
    } else {
        resolve_managed_path(workspace_root, stored_path)
    }
}

/// Total byte size of regular files under `dir` (recursive). Missing dirs return 0.
pub fn dir_size_bytes(dir: &Path) -> AppResult<u64> {
    if !dir.exists() {
        return Ok(0);
    }
    let mut total = 0u64;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(path) = stack.pop() {
        let entries = match std::fs::read_dir(&path) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let p = entry.path();
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.is_dir() {
                stack.push(p);
            } else if meta.is_file() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    Ok(total)
}