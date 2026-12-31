use chrono::Utc;
use rusqlite::Connection;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::features::backup::models::{
    BackupDestination, BackupRetentionPolicy, BackupSchedule, UpdateBackupRetentionInput,
    UpdateBackupScheduleInput, UpsertBackupDestinationInput,
};

fn parse_weekdays(json: Option<String>) -> Vec<u8> {
    let Some(raw) = json else {
        return Vec::new();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn weekdays_json(days: &[u8]) -> String {
    serde_json::to_string(days).unwrap_or_else(|_| "[]".into())
}

pub fn list_destinations(conn: &Connection) -> AppResult<Vec<BackupDestination>> {
    let mut stmt = conn.prepare(
        "SELECT id, path, label, enabled, sort_order, created_at, updated_at
         FROM backup_destinations ORDER BY sort_order ASC, label COLLATE NOCASE ASC",
    )?;
    let rows = stmt
        .query_map([], |row| {
            Ok(BackupDestination {
                id: row.get(0)?,
                path: row.get(1)?,
                label: row.get(2)?,
                enabled: row.get::<_, i64>(3)? != 0,
                sort_order: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn upsert_destination(
    conn: &Connection,
    input: UpsertBackupDestinationInput,
) -> AppResult<BackupDestination> {
    let now = Utc::now().to_rfc3339();
    let id = input
        .id
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    if !std::path::Path::new(&input.path).is_absolute() {
        return Err(AppError::validation("destination path must be absolute"));
    }
    let exists: i64 = conn.query_row(
        "SELECT COUNT(1) FROM backup_destinations WHERE id = ?1",
        [&id],
        |row| row.get(0),
    )?;
    if exists > 0 {
        conn.execute(
            "UPDATE backup_destinations SET path = ?2, label = ?3, enabled = ?4, sort_order = ?5, updated_at = ?6 WHERE id = ?1",
            (
                &id,
                &input.path,
                input.label.as_deref(),
                i64::from(input.enabled),
                input.sort_order,
                &now,
            ),
        )?;
    } else {
        conn.execute(
            "INSERT INTO backup_destinations (id, path, label, enabled, sort_order, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            (
                &id,
                &input.path,
                input.label.as_deref(),
                i64::from(input.enabled),
                input.sort_order,
                &now,
            ),
        )?;
    }
    get_destination(conn, &id)
}

pub fn get_destination(conn: &Connection, id: &str) -> AppResult<BackupDestination> {
    conn.query_row(
        "SELECT id, path, label, enabled, sort_order, created_at, updated_at FROM backup_destinations WHERE id = ?1",
        [id],
        |row| {
            Ok(BackupDestination {
                id: row.get(0)?,
                path: row.get(1)?,
                label: row.get(2)?,
                enabled: row.get::<_, i64>(3)? != 0,
                sort_order: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )
    .map_err(|_| AppError::not_found("destination not found"))
}

pub fn delete_destination(conn: &Connection, id: &str) -> AppResult<()> {
    let n = conn.execute("DELETE FROM backup_destinations WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found("destination not found"));
    }
    Ok(())
}

pub fn get_schedule(conn: &Connection) -> AppResult<BackupSchedule> {
    conn.query_row(
        "SELECT id, enabled, frequency, weekdays_json, day_of_month, interval_hours,
                run_on_exit, run_missed_on_startup, notify_on_success, notify_on_failure,
                last_run_at, last_success_at, updated_at
         FROM backup_schedule WHERE id = 'default'",
        [],
        |row| {
            Ok(BackupSchedule {
                id: row.get(0)?,
                enabled: row.get::<_, i64>(1)? != 0,
                frequency: row.get(2)?,
                weekdays: parse_weekdays(row.get(3)?),
                day_of_month: row.get::<_, Option<i64>>(4)?.map(|v| v as u32),
                interval_hours: row.get::<_, Option<i64>>(5)?.map(|v| v as u32),
                run_on_exit: row.get::<_, i64>(6)? != 0,
                run_missed_on_startup: row.get::<_, i64>(7)? != 0,
                notify_on_success: row.get::<_, i64>(8)? != 0,
                notify_on_failure: row.get::<_, i64>(9)? != 0,
                last_run_at: row.get(10)?,
                last_success_at: row.get(11)?,
                updated_at: row.get(12)?,
            })
        },
    )
    .map_err(|e| AppError::Database(e))
}

pub fn update_schedule(conn: &Connection, input: UpdateBackupScheduleInput) -> AppResult<BackupSchedule> {
    let now = Utc::now().to_rfc3339();
    let weekdays = input.weekdays.unwrap_or_default();
    conn.execute(
        "UPDATE backup_schedule SET enabled = ?1, frequency = ?2, weekdays_json = ?3, day_of_month = ?4,
         interval_hours = ?5, run_on_exit = ?6, run_missed_on_startup = ?7, notify_on_success = ?8,
         notify_on_failure = ?9, updated_at = ?10 WHERE id = 'default'",
        (
            i64::from(input.enabled),
            &input.frequency,
            weekdays_json(&weekdays),
            input.day_of_month.map(|v| v as i64),
            input.interval_hours.map(|v| v as i64),
            i64::from(input.run_on_exit),
            i64::from(input.run_missed_on_startup),
            i64::from(input.notify_on_success),
            i64::from(input.notify_on_failure),
            &now,
        ),
    )?;
    get_schedule(conn)
}

pub fn touch_schedule_run(conn: &Connection, success: bool) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    if success {
        conn.execute(
            "UPDATE backup_schedule SET last_run_at = ?1, last_success_at = ?1 WHERE id = 'default'",
            [&now],
        )?;
    } else {
        conn.execute(
            "UPDATE backup_schedule SET last_run_at = ?1 WHERE id = 'default'",
            [&now],
        )?;
    }
    Ok(())
}

pub fn get_retention(conn: &Connection) -> AppResult<BackupRetentionPolicy> {
    conn.query_row(
        "SELECT id, enabled, keep_recent_count, keep_daily_days, keep_weekly_weeks,
                keep_monthly_months, max_total_bytes, updated_at
         FROM backup_retention_policy WHERE id = 'default'",
        [],
        |row| {
            Ok(BackupRetentionPolicy {
                id: row.get(0)?,
                enabled: row.get::<_, i64>(1)? != 0,
                keep_recent_count: row.get::<_, i64>(2)? as u32,
                keep_daily_days: row.get::<_, i64>(3)? as u32,
                keep_weekly_weeks: row.get::<_, i64>(4)? as u32,
                keep_monthly_months: row.get::<_, i64>(5)? as u32,
                max_total_bytes: row.get::<_, Option<i64>>(6)?.map(|v| v as u64),
                updated_at: row.get(7)?,
            })
        },
    )
    .map_err(|e| AppError::Database(e))
}

pub fn update_retention(
    conn: &Connection,
    input: UpdateBackupRetentionInput,
) -> AppResult<BackupRetentionPolicy> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE backup_retention_policy SET enabled = ?1, keep_recent_count = ?2, keep_daily_days = ?3,
         keep_weekly_weeks = ?4, keep_monthly_months = ?5, max_total_bytes = ?6, updated_at = ?7
         WHERE id = 'default'",
        (
            i64::from(input.enabled),
            input.keep_recent_count as i64,
            input.keep_daily_days as i64,
            input.keep_weekly_weeks as i64,
            input.keep_monthly_months as i64,
            input.max_total_bytes.map(|v| v as i64),
            &now,
        ),
    )?;
    get_retention(conn)
}
