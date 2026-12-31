use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::features::backup::archive::{
    extract_archive_to_filtered, open_plain_archive, read_manifest_for_archive,
};
use crate::features::backup::chain::{chain_warnings, resolve_backup_chain};
use crate::features::backup::crypto::is_encrypted_archive;
use crate::features::backup::models::{RestorePreview, RestoreScope};
use crate::features::backup::verify::{verify_archive, verify_staged_database};
use crate::features::backup::manifest::BackupManifest;
use crate::db::migrations;

pub fn build_restore_preview(
    paths: &WorkspacePaths,
    archive_path: &Path,
    decryption_password: Option<&str>,
) -> AppResult<RestorePreview> {
    let encrypted = is_encrypted_archive(archive_path);
    if encrypted && decryption_password.is_none() {
        let manifest = read_manifest_for_archive(archive_path, None)?;
        let mut warnings = chain_warnings(&manifest, archive_path);
        warnings.push(
            "Encrypted backup: enter the password to verify contents before restoring.".into(),
        );
        let required_bytes: u64 = manifest.files.iter().map(|f| f.size).sum();
        return Ok(RestorePreview {
            archive_path: archive_path.display().to_string(),
            manifest,
            required_bytes,
            warnings,
            requires_decryption_password: true,
            incremental_chain_length: 1,
        });
    }

    let verify = verify_archive(archive_path, decryption_password);
    let manifest = verify
        .manifest
        .clone()
        .ok_or_else(|| AppError::msg("could not read backup manifest"))?;
    if !verify.passed {
        return Err(AppError::validation(format!(
            "backup verification failed: {}",
            verify.errors.join("; ")
        )));
    }

    let mut warnings = chain_warnings(&manifest, archive_path);
    if manifest
        .workspace_root_hint
        .as_ref()
        .is_some_and(|h| h != paths.root.display().to_string())
    {
        warnings.push(
            "This backup was taken from a different workspace path; restoring replaces current data."
                .into(),
        );
    }

    let required_bytes: u64 = manifest.files.iter().map(|f| f.size).sum();

    let chain_len = resolve_backup_chain(archive_path, decryption_password)
        .map(|c| c.len() as u32)
        .unwrap_or(1);

    Ok(RestorePreview {
        archive_path: archive_path.display().to_string(),
        manifest,
        required_bytes,
        warnings,
        requires_decryption_password: encrypted,
        incremental_chain_length: chain_len,
    })
}

pub fn staging_dir(paths: &WorkspacePaths, backup_id: &str) -> PathBuf {
    paths.meta.join("restore-staging").join(backup_id)
}

pub fn extract_to_staging(
    archive_path: &Path,
    paths: &WorkspacePaths,
    manifest: &BackupManifest,
    cancel: &std::sync::atomic::AtomicBool,
    decryption_password: Option<&str>,
    scope: &RestoreScope,
) -> AppResult<PathBuf> {
    let stage = staging_dir(paths, &manifest.backup_id);
    if stage.exists() {
        std::fs::remove_dir_all(&stage)?;
    }
    std::fs::create_dir_all(&stage)?;
    let chain = resolve_backup_chain(archive_path, decryption_password)?;
    let decrypt_dir = paths.meta.join("restore-decrypt");
    std::fs::create_dir_all(&decrypt_dir)?;
    let include = if scope.is_full() {
        None
    } else {
        Some(scope.to_zip_prefixes())
    };
    for member in chain {
        let plain = open_plain_archive(&member, decryption_password, &decrypt_dir)?;
        extract_archive_to_filtered(&plain, &stage, cancel, include.as_deref())?;
        if plain != member {
            let _ = std::fs::remove_file(&plain);
        }
    }
    if scope.database {
        let db_path = stage.join("database/hobonichi.db");
        if !db_path.is_file() {
            return Err(AppError::msg("staged backup missing database/hobonichi.db"));
        }
        verify_staged_database(&db_path)?;
    }
    Ok(stage)
}

pub fn activate_staged_workspace(
    paths: &WorkspacePaths,
    stage: &Path,
    scope: &RestoreScope,
) -> AppResult<PathBuf> {
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%S").to_string();
    let quarantine = paths.meta.join(format!("pre-restore-{stamp}"));
    std::fs::create_dir_all(&quarantine)?;

    let move_dir = |name: &str, target: &Path| -> AppResult<()> {
        if target.exists() {
            let dest = quarantine.join(name);
            std::fs::rename(target, &dest)?;
        }
        Ok(())
    };

    if scope.notes {
        move_dir("notes", &paths.notes)?;
    }
    if scope.sql {
        move_dir("sql", &paths.sql)?;
    }
    if scope.journal {
        move_dir("journal", &paths.journal)?;
    }
    if scope.attachments {
        move_dir("attachments", &paths.attachments)?;
    }

    if scope.database && paths.database.exists() {
        let dest = quarantine.join("hobonichi.db");
        std::fs::rename(&paths.database, &dest)?;
    }

    let copy_tree = |prefix: &str, dest: &Path| -> AppResult<()> {
        let src = stage.join(format!("files/{prefix}"));
        if src.is_dir() {
            std::fs::create_dir_all(dest)?;
            copy_dir_recursive(&src, dest)?;
        }
        Ok(())
    };

    if scope.notes {
        copy_tree("notes", &paths.notes)?;
    }
    if scope.sql {
        copy_tree("sql", &paths.sql)?;
    }
    if scope.journal {
        copy_tree("journal", &paths.journal)?;
    }
    if scope.attachments {
        copy_tree("attachments", &paths.attachments)?;
    }

    if scope.database {
        let staged_db = stage.join("database/hobonichi.db");
        std::fs::create_dir_all(paths.database.parent().unwrap());
        std::fs::copy(&staged_db, &paths.database)?;
        let conn = rusqlite::Connection::open(&paths.database)?;
        migrations::run_pending(&conn)?;
    }

    let _ = scope.workspace_settings;
    let _ = scope.ui_preferences;

    Ok(quarantine)
}

fn copy_dir_recursive(src: &Path, dest: &Path) -> AppResult<()> {
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let target = dest.join(entry.file_name());
        if file_type.is_dir() {
            std::fs::create_dir_all(&target)?;
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

pub fn read_manifest(archive_path: &Path) -> AppResult<BackupManifest> {
    read_manifest_for_archive(archive_path, None)
}

const PENDING_RESTORE_FILE: &str = "pending-restore.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingRestore {
    pub archive_path: String,
    pub staging_dir: String,
    pub safety_backup_path: Option<String>,
    #[serde(default)]
    pub scope: Option<RestoreScope>,
}

pub fn pending_restore_path(paths: &WorkspacePaths) -> PathBuf {
    paths.meta.join(PENDING_RESTORE_FILE)
}

pub fn queue_pending_restore(paths: &WorkspacePaths, pending: &PendingRestore) -> AppResult<()> {
    let json = serde_json::to_vec_pretty(pending)?;
    std::fs::write(pending_restore_path(paths), json)?;
    Ok(())
}

pub fn apply_pending_restore(paths: &WorkspacePaths) -> AppResult<Option<PathBuf>> {
    let file = pending_restore_path(paths);
    if !file.is_file() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&file)?;
    let pending: PendingRestore = serde_json::from_str(&raw)?;
    let stage = PathBuf::from(&pending.staging_dir);
    if !stage.is_dir() {
        std::fs::remove_file(&file)?;
        return Err(AppError::msg("pending restore staging directory missing"));
    }
    let scope = pending.scope.clone().unwrap_or_default();
    let quarantine = activate_staged_workspace(paths, &stage, &scope)?;
    let _ = std::fs::remove_dir_all(stage.parent().unwrap_or(&stage));
    std::fs::remove_file(&file)?;
    Ok(Some(quarantine))
}