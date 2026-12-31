use std::path::{Path, PathBuf};

use crate::core::error::{AppError, AppResult};
use crate::features::backup::archive::read_manifest_for_archive;
use crate::features::backup::manifest::BackupManifest;

const MAX_CHAIN_LEN: usize = 64;

pub fn find_backup_archive_in_dir(dir: &Path, backup_id: &str) -> AppResult<PathBuf> {
    let expected = format!("MyHobonichi-backup-{backup_id}.zip");
    let direct = dir.join(&expected);
    if direct.is_file() {
        return Ok(direct);
    }
    if !dir.is_dir() {
        return Err(AppError::not_found(format!(
            "backup {backup_id} not found in {}",
            dir.display()
        )));
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if !name.starts_with("MyHobonichi-backup-") || !name.ends_with(".zip") {
            continue;
        }
        if let Ok(manifest) = read_manifest_for_archive(&path, None) {
            if manifest.backup_id == backup_id {
                return Ok(path);
            }
        }
    }
    Err(AppError::not_found(format!(
        "backup {backup_id} not found in {}",
        dir.display()
    )))
}

/// Oldest full/incremental ancestor first, newest last.
pub fn resolve_backup_chain(
    archive_path: &Path,
    password: Option<&str>,
) -> AppResult<Vec<PathBuf>> {
    let dir = archive_path
        .parent()
        .ok_or_else(|| AppError::msg("invalid archive path"))?;
    let mut newest_first = Vec::new();
    let mut current = archive_path.to_path_buf();
    loop {
        let manifest = read_manifest_for_archive(&current, password)?;
        newest_first.push(current.clone());
        let Some(parent_id) = manifest.parent_backup_id.clone() else {
            break;
        };
        if newest_first.len() > MAX_CHAIN_LEN {
            return Err(AppError::validation("backup incremental chain is too long"));
        }
        current = find_backup_archive_in_dir(dir, &parent_id)?;
    }
    newest_first.reverse();
    Ok(newest_first)
}

pub fn chain_warnings(manifest: &BackupManifest, archive_path: &Path) -> Vec<String> {
    let mut warnings = Vec::new();
    if manifest.parent_backup_id.is_some() {
        let dir = archive_path.parent().unwrap_or_else(|| Path::new("."));
        if let Some(parent_id) = &manifest.parent_backup_id {
            if find_backup_archive_in_dir(dir, parent_id).is_err() {
                warnings.push(format!(
                    "Incremental backup requires parent archive {parent_id} in the same folder."
                ));
            }
        }
    }
    warnings
}