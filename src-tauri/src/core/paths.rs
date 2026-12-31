use std::path::{Path, PathBuf};

use crate::core::error::{AppError, AppResult};

/// Names under the workspace root (user data, not the Git repo).
pub const META_DIR: &str = ".hobonichi";
pub const DB_FILE: &str = "hobonichi.db";
pub const NOTES_DIR: &str = "notes";
pub const ATTACHMENTS_DIR: &str = "attachments";
pub const SQL_DIR: &str = "sql";
pub const JOURNAL_DIR: &str = "journal";
pub const BACKUPS_DIR: &str = "backups";

#[derive(Debug, Clone)]
pub struct WorkspacePaths {
    pub root: PathBuf,
    pub meta: PathBuf,
    pub database: PathBuf,
    pub notes: PathBuf,
    pub attachments: PathBuf,
    pub sql: PathBuf,
    pub journal: PathBuf,
    pub backups: PathBuf,
}

impl WorkspacePaths {
    pub fn new(root: PathBuf) -> Self {
        Self {
            meta: root.join(META_DIR),
            database: root.join(META_DIR).join(DB_FILE),
            notes: root.join(NOTES_DIR),
            attachments: root.join(ATTACHMENTS_DIR),
            sql: root.join(SQL_DIR),
            journal: root.join(JOURNAL_DIR),
            backups: root.join(META_DIR).join(BACKUPS_DIR),
            root,
        }
    }

    pub fn ensure_directories(&self) -> AppResult<()> {
        for dir in [
            &self.root,
            &self.meta,
            &self.notes,
            &self.attachments,
            &self.sql,
            &self.journal,
            &self.backups,
        ] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    pub fn database_exists(&self) -> bool {
        self.database.is_file()
    }
}

/// Default workspace under the OS app-data directory (Windows: `%APPDATA%`).
pub fn default_workspace_root(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("Hobonichi").join("workspace")
}

/// Persisted workspace root override (outside the workspace DB for relocation).
pub fn workspace_root_config_file(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("Hobonichi").join("workspace-root.txt")
}

pub fn read_configured_workspace_root(app_data_dir: &Path) -> Option<PathBuf> {
    let file = workspace_root_config_file(app_data_dir);
    let text = std::fs::read_to_string(file).ok()?;
    let trimmed = text.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(PathBuf::from(trimmed))
    }
}

pub fn write_configured_workspace_root(app_data_dir: &Path, root: &Path) -> AppResult<()> {
    if !root.is_absolute() {
        return Err(AppError::msg("workspace root must be an absolute path"));
    }
    let file = workspace_root_config_file(app_data_dir);
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(file, format!("{}\n", root.display()))?;
    Ok(())
}

pub fn resolve_workspace_root(
    app_data_dir: &Path,
    configured: Option<&str>,
) -> AppResult<WorkspacePaths> {
    let root = match configured {
        Some(path) if !path.trim().is_empty() => PathBuf::from(path),
        _ => read_configured_workspace_root(app_data_dir)
            .unwrap_or_else(|| default_workspace_root(app_data_dir)),
    };
    if root.is_absolute() {
        Ok(WorkspacePaths::new(root))
    } else {
        Err(AppError::msg(
            "workspace path must be absolute; relative paths are not allowed",
        ))
    }
}