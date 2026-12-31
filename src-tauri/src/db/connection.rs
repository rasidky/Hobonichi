use std::sync::Mutex;

use rusqlite::Connection;

use crate::core::error::AppResult;
use crate::core::paths::WorkspacePaths;
use crate::db::migrations;

pub struct Database {
    inner: Mutex<Connection>,
    pub db_path: std::path::PathBuf,
}

impl Database {
    pub fn open(paths: &WorkspacePaths) -> AppResult<Self> {
        let conn = Connection::open(&paths.database)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )?;

        let already_applied = migrations::list_applied(&conn)?;
        if !already_applied.is_empty() && !migrations::pending_versions(&conn)?.is_empty() {
            crate::features::backup::service::pre_migration_safety_backup(paths, &conn)?;
        }
        let applied = migrations::run_pending(&conn)?;
        if !applied.is_empty() {
            tracing::info!(?applied, "migrations applied at startup");
        }

        Ok(Self {
            inner: Mutex::new(conn),
            db_path: paths.database.clone(),
        })
    }

    pub fn with_conn<F, T>(&self, f: F) -> AppResult<T>
    where
        F: FnOnce(&Connection) -> AppResult<T>,
    {
        let guard = self
            .inner
            .lock()
            .map_err(|_| crate::core::error::AppError::msg("database lock poisoned"))?;
        f(&guard)
    }

    pub fn applied_migrations(&self) -> AppResult<Vec<String>> {
        self.with_conn(|conn| migrations::list_applied(conn))
    }
}