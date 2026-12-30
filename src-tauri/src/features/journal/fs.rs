use std::path::{Path, PathBuf};

use crate::core::error::{AppError, AppResult};

/// Journal bodies live as `journal/YYYY-MM-DD.md` (one primary entry per date).
pub fn validate_journal_file_name(file_path: &str) -> AppResult<()> {
    if file_path.len() != 14 || !file_path.ends_with(".md") {
        return Err(AppError::validation("journal file must be YYYY-MM-DD.md"));
    }
    let date_part = &file_path[..10];
    if chrono::NaiveDate::parse_from_str(date_part, "%Y-%m-%d").is_err() {
        return Err(AppError::validation("journal file name must be a valid date"));
    }
    if file_path.contains(['/', '\\', '\0']) {
        return Err(AppError::forbidden("journal path traversal"));
    }
    Ok(())
}

pub fn file_name_for_date(entry_date: &str) -> AppResult<String> {
    if chrono::NaiveDate::parse_from_str(entry_date, "%Y-%m-%d").is_err() {
        return Err(AppError::validation("entry_date must be YYYY-MM-DD"));
    }
    Ok(format!("{entry_date}.md"))
}

pub fn resolve_journal_path(journal_root: &Path, file_path: &str) -> AppResult<PathBuf> {
    validate_journal_file_name(file_path)?;
    Ok(journal_root.join(file_path))
}