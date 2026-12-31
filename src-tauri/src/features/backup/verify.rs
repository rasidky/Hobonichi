use std::fs::File;
use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};
use zip::ZipArchive;

use crate::core::error::AppResult;
use crate::features::backup::archive::{open_plain_archive, read_manifest_for_archive};
use crate::features::backup::crypto::is_encrypted_archive;
use crate::features::backup::manifest::{BackupManifest, MANIFEST_NAME};
use crate::features::backup::models::VerifyBackupResult;
use crate::features::files::fs::sha256_hex_bytes;

fn hash_zip_entry(archive: &mut ZipArchive<File>, path: &str) -> AppResult<String> {
    let mut file = archive.by_name(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let digest = hasher.finalize();
    Ok(sha256_hex_bytes(digest.as_slice()))
}

pub fn verify_archive(archive_path: &Path, decryption_password: Option<&str>) -> VerifyBackupResult {
    let mut errors = Vec::new();
    let staging_parent = archive_path.parent().unwrap_or_else(|| Path::new("."));
    let decrypt_staging = staging_parent.join(".backup-verify-tmp");
    let plain_path = if is_encrypted_archive(archive_path) {
        match open_plain_archive(archive_path, decryption_password, &decrypt_staging) {
            Ok(p) => p,
            Err(err) => {
                return VerifyBackupResult {
                    archive_path: archive_path.display().to_string(),
                    passed: false,
                    errors: vec![err.to_string()],
                    manifest: read_manifest_for_archive(archive_path, None).ok(),
                };
            }
        }
    } else {
        archive_path.to_path_buf()
    };
    let verify_target = plain_path.as_path();

    let manifest = match read_manifest_for_archive(archive_path, decryption_password) {
        Ok(m) => m,
        Err(err) => {
            return VerifyBackupResult {
                archive_path: archive_path.display().to_string(),
                passed: false,
                errors: vec![err.to_string()],
                manifest: None,
            };
        }
    };

    if !manifest.is_complete() {
        errors.push("backup manifest is not marked complete".to_string());
    }

    let file = match File::open(verify_target) {
        Ok(f) => f,
        Err(err) => {
            return VerifyBackupResult {
                archive_path: archive_path.display().to_string(),
                passed: false,
                errors: vec![err.to_string()],
                manifest: Some(manifest),
            };
        }
    };

    let mut archive = match ZipArchive::new(file) {
        Ok(z) => z,
        Err(err) => {
            return VerifyBackupResult {
                archive_path: archive_path.display().to_string(),
                passed: false,
                errors: vec![err.to_string()],
                manifest: Some(manifest),
            };
        }
    };

    if archive.by_name(MANIFEST_NAME).is_err() {
        errors.push("missing manifest.json in archive".to_string());
    }

    for entry in &manifest.files {
        match hash_zip_entry(&mut archive, &entry.path) {
            Ok(hash) if hash == entry.sha256 => {}
            Ok(hash) => errors.push(format!(
                "hash mismatch for {} (expected {}, got {})",
                entry.path, entry.sha256, hash
            )),
            Err(err) => errors.push(format!("missing or unreadable {}: {err}", entry.path)),
        }
    }

    if let Ok(conn) = rusqlite::Connection::open(":memory:") {
        // Extract DB into memory is heavy; integrity checked at restore staging.
        let _ = conn;
    }

    let result = VerifyBackupResult {
        archive_path: archive_path.display().to_string(),
        passed: errors.is_empty(),
        errors,
        manifest: Some(manifest),
    };
    if plain_path != archive_path {
        let _ = std::fs::remove_file(&plain_path);
    }
    result
}

pub fn verify_staged_database(db_path: &Path) -> AppResult<()> {
    let conn = rusqlite::Connection::open(db_path)?;
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if integrity != "ok" {
        return Err(crate::core::error::AppError::msg(format!(
            "database integrity_check: {integrity}"
        )));
    }
    Ok(())
}

pub fn schema_compatible(manifest: &BackupManifest, applied: &[String]) -> bool {
    if manifest.schema_versions.is_empty() {
        return true;
    }
    manifest
        .schema_versions
        .iter()
        .all(|v| applied.contains(v))
}