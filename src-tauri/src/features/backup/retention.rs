use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};

use crate::core::error::{AppError, AppResult};
use crate::features::backup::archive::read_manifest_from_archive;
use crate::features::backup::models::{
    BackupRecord, BackupRetentionPolicy, RetentionApplyResult, RetentionPreviewItem,
    RetentionPreviewResult,
};
use crate::features::backup::repo;
use rusqlite::Connection;

#[derive(Debug, Clone)]
struct ArchiveMeta {
    path: PathBuf,
    bytes: u64,
    created_at: DateTime<Utc>,
    backup_id: String,
    pinned: bool,
    verified: bool,
}

fn list_archives_in_dir(dir: &Path, pinned_ids: &HashSet<String>) -> AppResult<Vec<ArchiveMeta>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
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
        let manifest = match read_manifest_from_archive(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let created_at = DateTime::parse_from_rfc3339(&manifest.created_at)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());
        let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        out.push(ArchiveMeta {
            path,
            bytes,
            created_at,
            backup_id: manifest.backup_id,
            pinned: pinned_ids.contains(&manifest.backup_id),
            verified: manifest.is_complete(),
        });
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(out)
}

fn collect_all_archives(
    destinations: &[PathBuf],
    pinned: &HashSet<String>,
) -> AppResult<Vec<ArchiveMeta>> {
    let mut all = Vec::new();
    for dest in destinations {
        all.extend(list_archives_in_dir(dest, pinned)?);
    }
    Ok(all)
}

fn compute_deletions(
    mut archives: Vec<ArchiveMeta>,
    policy: &BackupRetentionPolicy,
) -> Vec<RetentionPreviewItem> {
    if archives.is_empty() {
        return Vec::new();
    }
    archives.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    let mut keep: HashSet<usize> = HashSet::new();

    for (i, _) in archives.iter().enumerate().take(policy.keep_recent_count as usize) {
        keep.insert(i);
    }

    let today = Utc::now().date_naive();
    let mut daily_buckets: HashMap<NaiveDate, usize> = HashMap::new();
    let mut weekly_buckets: HashMap<NaiveDate, usize> = HashMap::new();
    let mut monthly_buckets: HashMap<(i32, u32), usize> = HashMap::new();

    for (i, arch) in archives.iter().enumerate() {
        let date = arch.created_at.date_naive();
        let days_ago = (today - date).num_days();
        if days_ago >= 0 && days_ago < policy.keep_daily_days as i64 {
            daily_buckets.entry(date).or_insert(i);
        }
        let week_start = date - Duration::days(date.weekday().num_days_from_monday() as i64);
        let weeks_ago = (today - week_start).num_days() / 7;
        if weeks_ago >= 0 && weeks_ago < policy.keep_weekly_weeks as i64 {
            weekly_buckets.entry(week_start).or_insert(i);
        }
        let months_ago = (today.year() - date.year()) * 12 + (today.month() as i32 - date.month() as i32);
        if months_ago >= 0 && months_ago < policy.keep_monthly_months as i32 {
            monthly_buckets
                .entry((date.year(), date.month()))
                .or_insert(i);
        }
    }
    for idx in daily_buckets.values() {
        keep.insert(*idx);
    }
    for idx in weekly_buckets.values() {
        keep.insert(*idx);
    }
    for idx in monthly_buckets.values() {
        keep.insert(*idx);
    }

    for (i, arch) in archives.iter().enumerate() {
        if arch.pinned {
            keep.insert(i);
        }
    }

    let last_verified = archives.iter().position(|a| a.verified);
    if let Some(idx) = last_verified {
        keep.insert(idx);
    }

    let mut delete = Vec::new();
    let mut kept_bytes: u64 = archives
        .iter()
        .enumerate()
        .filter(|(i, _)| keep.contains(i))
        .map(|(_, a)| a.bytes)
        .sum();

    for (i, arch) in archives.iter().enumerate() {
        if keep.contains(&i) {
            continue;
        }
        if arch.pinned {
            continue;
        }
        if let Some(max_bytes) = policy.max_total_bytes {
            if kept_bytes <= max_bytes {
                delete.push(RetentionPreviewItem {
                    archive_path: arch.path.display().to_string(),
                    bytes: arch.bytes,
                    reason: "exceeds max_total_bytes after protected keeps".into(),
                });
                continue;
            }
        }
        delete.push(RetentionPreviewItem {
            archive_path: arch.path.display().to_string(),
            bytes: arch.bytes,
            reason: "outside retention windows".into(),
        });
    }

    if let Some(max_bytes) = policy.max_total_bytes {
        let mut total: u64 = archives.iter().map(|a| a.bytes).sum();
        for item in delete.iter().rev() {
            if total <= max_bytes {
                break;
            }
            total = total.saturating_sub(item.bytes);
        }
        let mut running = archives.iter().map(|a| a.bytes).sum::<u64>();
        let mut extra = Vec::new();
        for (i, arch) in archives.iter().enumerate() {
            if keep.contains(&i) || arch.pinned {
                continue;
            }
            if running <= max_bytes {
                break;
            }
            if delete.iter().any(|d| d.archive_path == arch.path.display().to_string()) {
                running = running.saturating_sub(arch.bytes);
                continue;
            }
            extra.push(RetentionPreviewItem {
                archive_path: arch.path.display().to_string(),
                bytes: arch.bytes,
                reason: "max_total_bytes cap".into(),
            });
            running = running.saturating_sub(arch.bytes);
        }
        delete.extend(extra);
    }

    let verified_paths: HashSet<String> = archives
        .iter()
        .filter(|a| a.verified)
        .map(|a| a.path.display().to_string())
        .collect();
    if verified_paths.len() == 1 {
        delete.retain(|d| !verified_paths.contains(&d.archive_path));
    }

    delete
}

pub fn preview_retention(
    conn: &Connection,
    destination_paths: &[String],
    policy: &BackupRetentionPolicy,
) -> AppResult<RetentionPreviewResult> {
    if !policy.enabled {
        return Ok(RetentionPreviewResult {
            items: Vec::new(),
            total_bytes: 0,
        });
    }
    let pinned_ids: HashSet<String> = repo::list_history(conn)?
        .into_iter()
        .filter(|r| r.pinned)
        .map(|r| r.id)
        .collect();
    let paths: Vec<PathBuf> = destination_paths.iter().map(PathBuf::from).collect();
    let archives = collect_all_archives(&paths, &pinned_ids)?;
    let items = compute_deletions(archives, policy);
    let total_bytes = items.iter().map(|i| i.bytes).sum();
    Ok(RetentionPreviewResult {
        items,
        total_bytes,
    })
}

pub fn apply_retention(
    conn: &Connection,
    destination_paths: &[String],
    policy: &BackupRetentionPolicy,
    dry_run: bool,
) -> AppResult<RetentionApplyResult> {
    let preview = preview_retention(conn, destination_paths, policy)?;
    if dry_run {
        return Ok(RetentionApplyResult {
            deleted_paths: preview.items.into_iter().map(|i| i.archive_path).collect(),
            freed_bytes: preview.total_bytes,
        });
    }
    let mut deleted = Vec::new();
    let mut freed = 0u64;
    for item in preview.items {
        let path = PathBuf::from(&item.archive_path);
        if !path.is_file() {
            continue;
        }
        if !item.archive_path.contains("MyHobonichi-backup-") {
            return Err(AppError::forbidden("refusing to delete non-MyHobonichi archive"));
        }
        let sidecar = path.with_extension("zip.meta.json");
        std::fs::remove_file(&path)?;
        let _ = std::fs::remove_file(sidecar);
        freed += item.bytes;
        deleted.push(item.archive_path);
    }
    Ok(RetentionApplyResult {
        deleted_paths: deleted,
        freed_bytes: freed,
    })
}

pub fn destination_paths_from_records(records: &[BackupRecord]) -> Vec<String> {
    let mut parents = HashSet::new();
    for r in records {
        if let Some(parent) = Path::new(&r.archive_path).parent() {
            parents.insert(parent.display().to_string());
        }
    }
    parents.into_iter().collect()
}
