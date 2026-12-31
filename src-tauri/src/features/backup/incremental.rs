use std::collections::HashMap;
use std::path::PathBuf;

use crate::core::error::AppResult;
use crate::features::backup::manifest::BackupManifest;
use crate::features::files::fs::sha256_file;

/// Keep database, meta, and file blobs whose hash differs from the parent manifest.
pub fn filter_changed_managed_files(
    parent_manifest: &BackupManifest,
    managed: &[(String, PathBuf)],
) -> AppResult<Vec<(String, PathBuf)>> {
    let parent_hashes: HashMap<&str, &str> = parent_manifest
        .files
        .iter()
        .map(|e| (e.path.as_str(), e.sha256.as_str()))
        .collect();

    let mut out = Vec::new();
    for (zip_path, source) in managed {
        let always_include = zip_path.starts_with("files/");
        if !always_include {
            out.push((zip_path.clone(), source.clone()));
            continue;
        }
        let hash = sha256_file(source)?;
        let changed = parent_hashes
            .get(zip_path.as_str())
            .is_none_or(|parent| *parent != hash.as_str());
        if changed {
            out.push((zip_path.clone(), source.clone()));
        }
    }
    Ok(out)
}

pub fn chain_root_id(parent: &BackupManifest) -> String {
    parent
        .chain_root_id
        .clone()
        .unwrap_or_else(|| parent.backup_id.clone())
}