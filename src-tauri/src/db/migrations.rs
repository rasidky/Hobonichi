use chrono::Utc;
use rusqlite::{Connection, Transaction};

use crate::core::error::{AppError, AppResult};

/// (version id, SQL batch)
const MIGRATION_SCRIPTS: &[(&str, &str)] = &[
    (
        "001_foundation",
        include_str!("../../migrations/001_foundation.sql"),
    ),
    (
        "002_core_schema",
        include_str!("../../migrations/002_core_schema.sql"),
    ),
    (
        "003_notes",
        include_str!("../../migrations/003_notes.sql"),
    ),
    (
        "004_tasks",
        include_str!("../../migrations/004_tasks.sql"),
    ),
    (
        "005_sql",
        include_str!("../../migrations/005_sql.sql"),
    ),
    (
        "006_files",
        include_str!("../../migrations/006_files.sql"),
    ),
    (
        "007_calendar_journal",
        include_str!("../../migrations/007_calendar_journal.sql"),
    ),
    (
        "008_search",
        include_str!("../../migrations/008_search.sql"),
    ),
    (
        "009_tasks_recurring",
        include_str!("../../migrations/009_tasks_recurring.sql"),
    ),
    (
        "010_sql_polish",
        include_str!("../../migrations/010_sql_polish.sql"),
    ),
    (
        "011_planner_polish",
        include_str!("../../migrations/011_planner_polish.sql"),
    ),
    (
        "012_search_polish",
        include_str!("../../migrations/012_search_polish.sql"),
    ),
    (
        "013_backup",
        include_str!("../../migrations/013_backup.sql"),
    ),
    (
        "014_backup_automation",
        include_str!("../../migrations/014_backup_automation.sql"),
    ),
];

pub fn script_count() -> usize {
    MIGRATION_SCRIPTS.len()
}

pub fn pending_versions(conn: &Connection) -> AppResult<Vec<&'static str>> {
    ensure_ledger(conn)?;
    let mut pending = Vec::new();
    for (version, _) in MIGRATION_SCRIPTS {
        if !is_applied(conn, version)? {
            pending.push(*version);
        }
    }
    Ok(pending)
}

pub fn run_pending(conn: &Connection) -> AppResult<Vec<String>> {
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    ensure_ledger(conn)?;

    let mut applied_now = Vec::new();
    for (version, sql) in MIGRATION_SCRIPTS {
        if is_applied(conn, version)? {
            continue;
        }
        apply_one(conn, version, sql)?;
        applied_now.push((*version).to_string());
    }
    Ok(applied_now)
}

fn ensure_ledger(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version TEXT PRIMARY KEY NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;
    Ok(())
}

fn is_applied(conn: &Connection, version: &str) -> AppResult<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(1) FROM schema_migrations WHERE version = ?1",
        [version],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

fn apply_one(conn: &Connection, version: &str, sql: &str) -> AppResult<()> {
    let tx: Transaction<'_> = conn
        .unchecked_transaction()
        .map_err(|err| AppError::Database(err))?;

    tx.execute_batch(sql)?;

    let applied_at = Utc::now().to_rfc3339();
    tx.execute(
        "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
        (version, applied_at),
    )?;

    tx.commit()?;
    tracing::info!(migration = version, "applied database migration");
    Ok(())
}

pub fn list_applied(conn: &Connection) -> AppResult<Vec<String>> {
    ensure_ledger(conn)?;
    let mut stmt = conn.prepare(
        "SELECT version FROM schema_migrations ORDER BY version ASC",
    )?;
    let versions = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(versions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_all_migrations_idempotently() {
        let conn = Connection::open_in_memory().expect("in-memory db");
        let first = run_pending(&conn).expect("first run");
        assert_eq!(first.len(), MIGRATION_SCRIPTS.len());

        let second = run_pending(&conn).expect("second run");
        assert!(second.is_empty());

        let applied = list_applied(&conn).expect("list");
        assert_eq!(applied.len(), MIGRATION_SCRIPTS.len());

        let notes_exists: i64 = conn
            .query_row(
                "SELECT COUNT(1) FROM sqlite_master WHERE name = 'notes'",
                [],
                |row| row.get(0),
            )
            .expect("count notes table");
        assert_eq!(notes_exists, 1);
    }
}