use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::core::error::{AppError, AppResult};

pub const MAX_SQL_BYTES: u64 = 10 * 1024 * 1024;

pub fn validate_file_name(file_path: &str) -> AppResult<()> {
    let is_plain = !file_path.is_empty()
        && file_path.len() <= 120
        && file_path.ends_with(".sql")
        && !file_path.contains(['/', '\\', ':', '\0'])
        && file_path != "."
        && file_path != ".."
        && !file_path.contains("..")
        && file_path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));

    if is_plain {
        Ok(())
    } else {
        Err(AppError::forbidden(format!(
            "script file path '{}' escapes the sql directory",
            file_path
        )))
    }
}

pub fn resolve_sql_path(sql_root: &Path, file_path: &str) -> AppResult<PathBuf> {
    validate_file_name(file_path)?;
    Ok(sql_root.join(file_path))
}

pub fn script_file_name(id: &str) -> String {
    format!("{id}.sql")
}

pub fn sha256_hex(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

pub fn read_text_file(path: &Path, max_bytes: u64) -> AppResult<String> {
    let meta = fs::metadata(path)
        .map_err(|err| AppError::not_found(format!("cannot read '{}': {err}", path.display())))?;
    if !meta.is_file() {
        return Err(AppError::validation(format!("'{}' is not a file", path.display())));
    }
    if meta.len() > max_bytes {
        return Err(AppError::validation(format!(
            "'{}' is larger than {} MB",
            path.display(),
            max_bytes / (1024 * 1024)
        )));
    }
    let bytes = fs::read(path)?;
    String::from_utf8(bytes)
        .map_err(|_| AppError::validation(format!("'{}' is not valid UTF-8 text", path.display())))
        .map(|s| s.replace("\r\n", "\n"))
}

pub fn read_script(sql_root: &Path, file_path: &str) -> AppResult<String> {
    let path = resolve_sql_path(sql_root, file_path)?;
    read_text_file(&path, MAX_SQL_BYTES)
}

pub fn write_atomic(path: &Path, content: &str) -> AppResult<()> {
    let parent = path
        .parent()
        .ok_or_else(|| AppError::validation("target path has no parent directory"))?;
    fs::create_dir_all(parent)?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| AppError::validation("target path has no file name"))?;
    let tmp = parent.join(format!(".{file_name}.tmp"));
    {
        let mut file = File::create(&tmp)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(AppError::Io(err));
    }
    Ok(())
}

pub fn write_script(sql_root: &Path, file_path: &str, content: &str) -> AppResult<()> {
    let path = resolve_sql_path(sql_root, file_path)?;
    write_atomic(&path, content)
}

pub fn remove_script_file(sql_root: &Path, file_path: &str) -> AppResult<()> {
    let path = resolve_sql_path(sql_root, file_path)?;
    if path.is_file() {
        fs::remove_file(path)?;
    }
    Ok(())
}