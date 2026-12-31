use chrono::Utc;
use rusqlite::Connection;

use crate::core::error::{AppError, AppResult};
use crate::features::backup::models::BackupRecord;

pub fn insert_history(conn: &Connection, record: &BackupRecord) -> AppResult<()> {
    conn.execute(
        "INSERT INTO backup_history (
            id, archive_path, backup_type, app_version, schema_version,
            created_at, description, file_count, total_bytes,
            verification_status, pinned, encrypted
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        (
            &record.id,
            &record.archive_path,
            &record.backup_type,
            &record.app_version,
            &record.schema_version,
            &record.created_at,
            record.description.as_deref(),
            record.file_count as i64,
            record.total_bytes as i64,
            &record.verification_status,
            i64::from(record.pinned),
            i64::from(record.encrypted),
        ),
    )?;
    Ok(())
}

pub fn list_history(conn: &Connection) -> AppResult<Vec<BackupRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, archive_path, backup_type, app_version, schema_version, created_at,
                description, file_count, total_bytes, verification_status, pinned, encrypted
         FROM backup_history
         ORDER BY created_at DESC
         LIMIT 200",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(BackupRecord {
                id: row.get(0)?,
                archive_path: row.get(1)?,
                backup_type: row.get(2)?,
                app_version: row.get(3)?,
                schema_version: row.get(4)?,
                created_at: row.get(5)?,
                description: row.get(6)?,
                file_count: row.get::<_, i64>(7)? as u64,
                total_bytes: row.get::<_, i64>(8)? as u64,
                verification_status: row.get(9)?,
                pinned: row.get::<_, i64>(10)? != 0,
                encrypted: row.get::<_, i64>(11)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn update_verification(conn: &Connection, id: &str, status: &str) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE backup_history SET verification_status = ?2 WHERE id = ?1",
        (id, status),
    )?;
    if n == 0 {
        return Err(AppError::not_found("backup record not found"));
    }
    Ok(())
}

pub fn set_pinned(conn: &Connection, id: &str, pinned: bool) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE backup_history SET pinned = ?2 WHERE id = ?1",
        (id, i64::from(pinned)),
    )?;
    if n == 0 {
        return Err(AppError::not_found("backup record not found"));
    }
    Ok(())
}

pub fn delete_history(conn: &Connection, id: &str) -> AppResult<()> {
    let pinned: i64 = conn
        .query_row(
            "SELECT pinned FROM backup_history WHERE id = ?1",
            [id],
            |row| row.get(0),
        )
        .unwrap_or(0);
    if pinned != 0 {
        return Err(AppError::forbidden(
            "pinned backups cannot be deleted from history",
        ));
    }
    conn.execute("DELETE FROM backup_history WHERE id = ?1", [id])?;
    Ok(())
}

pub fn export_workspace_settings_json(conn: &Connection) -> AppResult<Vec<u8>> {
    let mut stmt =
        conn.prepare("SELECT key, value, updated_at FROM workspace_settings ORDER BY key")?;
    let rows = stmt
        .query_map([], |row| {
            Ok(serde_json::json!({
                "key": row.get::<_, String>(0)?,
                "value": row.get::<_, String>(1)?,
                "updatedAt": row.get::<_, String>(2)?,
            }))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(serde_json::to_vec_pretty(&rows)?)
}

pub fn latest_success(conn: &Connection) -> AppResult<Option<BackupRecord>> {
    let mut list = list_history(conn)?;
    list.retain(|r| r.verification_status == "passed" || r.verification_status == "verified");
    Ok(list.into_iter().next())
}