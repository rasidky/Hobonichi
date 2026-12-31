use std::path::Path;

use rusqlite::Connection;

use crate::core::error::{AppError, AppResult};

/// Consistent SQLite snapshot via the Online Backup API (safe with WAL).
pub fn backup_database_to_file(src: &Connection, dest_path: &Path) -> AppResult<()> {
    if let Some(parent) = dest_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut dest = Connection::open(dest_path)?;
    dest.execute_batch(
        "PRAGMA journal_mode = DELETE;
         PRAGMA foreign_keys = ON;",
    )?;

    let mut backup = rusqlite::backup::Backup::new(src, &mut dest)
        .map_err(|err| AppError::msg(format!("database backup failed: {err}")))?;
    backup
        .run_to_completion(256, std::time::Duration::from_millis(50), None)
        .map_err(|err| AppError::msg(format!("database backup failed: {err}")))?;

    let integrity: String = dest.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if integrity != "ok" {
        return Err(AppError::msg(format!(
            "backup database failed integrity_check: {integrity}"
        )));
    }
    Ok(())
}

pub fn integrity_check(conn: &Connection) -> AppResult<bool> {
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    Ok(integrity == "ok")
}