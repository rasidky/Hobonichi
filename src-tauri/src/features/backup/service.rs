use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::Utc;
use rusqlite::Connection;
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::db::connection::Database;
use crate::db::migrations;
use crate::features::backup::archive::{
    build_zip, collect_managed_files, read_manifest_for_archive,
};
use crate::features::backup::crypto::encrypt_file;
use crate::features::backup::incremental::{chain_root_id, filter_changed_managed_files};
use crate::features::backup::manifest::{BackupManifest, BACKUP_FORMAT_VERSION};
use crate::features::backup::models::{
    BackupOverview, BackupProgressEvent, BackupRecord, CreateBackupInput, RestoreExecuteInput,
    RestoreExecuteResult, RestorePreview, RestoreScope, VerifyBackupResult, WorkspaceHealthReport,
};
use crate::features::backup::repo;
use crate::features::backup::restore::{
    activate_staged_workspace, build_restore_preview, extract_to_staging, queue_pending_restore,
    PendingRestore,
};
use crate::features::backup::snapshot::{backup_database_to_file, integrity_check};
use crate::features::backup::verify::verify_archive;

pub struct BackupCoordinator {
    pub cancel: AtomicBool,
    pub in_progress: AtomicBool,
}

impl BackupCoordinator {
    pub fn new() -> Self {
        Self {
            cancel: AtomicBool::new(false),
            in_progress: AtomicBool::new(false),
        }
    }

    pub fn begin(&self) -> AppResult<()> {
        if self
            .in_progress
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return Err(AppError::conflict(
                "another backup or restore is already running",
            ));
        }
        self.cancel.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn finish(&self) {
        self.in_progress.store(false, Ordering::SeqCst);
        self.cancel.store(false, Ordering::SeqCst);
    }

    pub fn request_cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}

fn emit_progress(app: &AppHandle, stage: &str, files_done: u64, bytes_done: u64) {
    let _ = app.emit(
        "backup://progress",
        BackupProgressEvent {
            stage: stage.into(),
            files_done,
            bytes_done,
            files_total: None,
            bytes_total: None,
        },
    );
}

pub fn backup_overview(
    database: &Database,
    coord: &BackupCoordinator,
) -> AppResult<BackupOverview> {
    let history = database.with_conn(repo::list_history)?;
    let last_verified = history
        .iter()
        .find(|r| r.verification_status == "passed")
        .map(|r| r.created_at.clone());
    let last_success = history.first().map(|r| r.created_at.clone());
    Ok(BackupOverview {
        last_successful_at: last_success,
        last_verified_at: last_verified,
        last_backup: history.into_iter().next(),
        backup_in_progress: coord.in_progress.load(Ordering::SeqCst),
    })
}

pub fn create_full_backup(
    app: &AppHandle,
    database: &Database,
    paths: &WorkspacePaths,
    coord: &BackupCoordinator,
    input: CreateBackupInput,
) -> AppResult<BackupRecord> {
    coord.begin()?;
    let result = create_full_backup_inner(app, database, paths, &coord.cancel, input);
    coord.finish();
    result
}

fn create_full_backup_inner(
    app: &AppHandle,
    database: &Database,
    paths: &WorkspacePaths,
    cancel: &AtomicBool,
    input: CreateBackupInput,
) -> AppResult<BackupRecord> {
    emit_progress(app, "preparing", 0, 0);
    let dest_dir = PathBuf::from(&input.destination_dir);
    if !dest_dir.is_absolute() {
        return Err(AppError::validation(
            "backup destination must be an absolute path",
        ));
    }
    std::fs::create_dir_all(&dest_dir)?;

    let backup_id = Uuid::new_v4().to_string();
    let archive_name = format!("MyHobonichi-backup-{backup_id}.zip");
    let archive_path = dest_dir.join(&archive_name);
    if archive_path.exists() {
        return Err(AppError::conflict("backup file already exists"));
    }

    let staging = paths.meta.join("backup-staging").join(&backup_id);
    if staging.exists() {
        std::fs::remove_dir_all(&staging)?;
    }
    std::fs::create_dir_all(&staging)?;
    let db_snapshot = staging.join("hobonichi.db");

    let (schema_versions, settings_json) = database.with_conn(|conn| {
        let versions = migrations::list_applied(conn)?;
        let settings = repo::export_workspace_settings_json(conn)?;
        Ok((versions, settings))
    })?;

    database.with_conn(|conn| {
        emit_progress(app, "database", 0, 0);
        backup_database_to_file(conn, &db_snapshot)?;
        Ok(())
    })?;

    let parent_manifest = if let Some(parent_path) = &input.parent_archive_path {
        let parent = PathBuf::from(parent_path);
        Some(read_manifest_for_archive(
            &parent,
            input.encryption_password.as_deref(),
        )?)
    } else {
        None
    };

    let backup_type = input
        .backup_type
        .clone()
        .or_else(|| {
            parent_manifest
                .as_ref()
                .map(|_| "incremental".to_string())
        })
        .unwrap_or_else(|| "full".to_string());

    let encrypt = input
        .encryption_password
        .as_ref()
        .is_some_and(|p| !p.trim().is_empty());

    let mut manifest = BackupManifest {
        format_version: BACKUP_FORMAT_VERSION,
        backup_id: backup_id.clone(),
        backup_type: backup_type.clone(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        schema_versions,
        created_at: Utc::now().to_rfc3339(),
        description: input.description.clone(),
        completion_status: "in_progress".to_string(),
        encrypted: encrypt,
        parent_backup_id: parent_manifest.as_ref().map(|m| m.backup_id.clone()),
        chain_root_id: parent_manifest
            .as_ref()
            .map(|m| chain_root_id(m)),
        workspace_root_hint: Some(paths.root.display().to_string()),
        files: Vec::new(),
        excluded: vec![
            "rebuildable: search FTS (may be reindexed after restore)".into(),
            "excluded: backup-staging, restore-staging, nested MyHobonichi-backup archives".into(),
        ],
    };

    let managed_roots = [
        ("notes", paths.notes.as_path()),
        ("sql", paths.sql.as_path()),
        ("journal", paths.journal.as_path()),
        ("attachments", paths.attachments.as_path()),
    ];
    emit_progress(app, "scanning", 0, 0);
    let all_managed = collect_managed_files(&managed_roots, cancel)?;
    let managed = if let Some(parent) = &parent_manifest {
        filter_changed_managed_files(parent, &all_managed)?
    } else {
        all_managed
    };
    let ui_prefs = input.ui_preferences_json.as_deref().map(|s| s.as_bytes());

    let zip_work_path = if encrypt {
        archive_path.with_extension("zip.plain.part")
    } else {
        archive_path.clone()
    };

    emit_progress(app, "archiving", 0, 0);
    build_zip(
        &zip_work_path,
        &mut manifest,
        &db_snapshot,
        &settings_json,
        ui_prefs,
        &managed,
        cancel,
    )?;

    emit_progress(app, "verifying", 0, 0);
    let verify = verify_archive(&zip_work_path, None);
    if !verify.passed {
        let _ = std::fs::remove_file(&zip_work_path);
        return Err(AppError::msg(format!(
            "backup verification failed: {}",
            verify.errors.join("; ")
        )));
    }

    if encrypt {
        emit_progress(app, "encrypting", 0, 0);
        let pwd = input.encryption_password.as_deref().unwrap_or_default();
        encrypt_file(&zip_work_path, &archive_path, pwd)?;
        let _ = std::fs::remove_file(&zip_work_path);
    }

    let file_count = manifest.files.len() as u64;
    let total_bytes = std::fs::metadata(&archive_path)?.len();
    let schema_version = manifest
        .schema_versions
        .last()
        .cloned()
        .unwrap_or_else(|| "unknown".into());

    let record = BackupRecord {
        id: backup_id.clone(),
        archive_path: archive_path.display().to_string(),
        backup_type,
        app_version: manifest.app_version.clone(),
        schema_version,
        created_at: manifest.created_at.clone(),
        description: manifest.description.clone(),
        file_count,
        total_bytes,
        verification_status: "passed".to_string(),
        pinned: false,
        encrypted: encrypt,
    };

    database.with_conn(|conn| repo::insert_history(conn, &record))?;
    write_sidecar(&archive_path, &manifest)?;
    let _ = std::fs::remove_dir_all(&staging);
    emit_progress(app, "complete", file_count, total_bytes);
    Ok(record)
}

fn write_sidecar(archive_path: &Path, manifest: &BackupManifest) -> AppResult<()> {
    let sidecar = archive_path.with_extension("zip.meta.json");
    let json = serde_json::to_vec_pretty(manifest)?;
    std::fs::write(sidecar, json)?;
    Ok(())
}

pub fn cancel_backup(coord: &BackupCoordinator) {
    coord.request_cancel();
}

pub fn list_backups(database: &Database, directory: Option<String>) -> AppResult<Vec<BackupRecord>> {
    if let Some(dir) = directory {
        let path = PathBuf::from(dir);
        return scan_backup_dir(&path);
    }
    database.with_conn(repo::list_history)
}

fn scan_backup_dir(dir: &Path) -> AppResult<Vec<BackupRecord>> {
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
        let manifest = match read_manifest_for_archive(&path, None) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if !manifest.is_complete() {
            continue;
        }
        let schema_version = manifest
            .schema_versions
            .last()
            .cloned()
            .unwrap_or_else(|| "unknown".into());
        out.push(BackupRecord {
            id: manifest.backup_id,
            archive_path: path.display().to_string(),
            backup_type: manifest.backup_type,
            app_version: manifest.app_version,
            schema_version,
            created_at: manifest.created_at,
            description: manifest.description,
            file_count: manifest.files.len() as u64,
            total_bytes: std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0),
            verification_status: "unknown".to_string(),
            pinned: false,
            encrypted: manifest.encrypted,
        });
    }
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(out)
}

pub fn verify_backup_file(
    archive_path: &Path,
    decryption_password: Option<&str>,
) -> VerifyBackupResult {
    verify_archive(archive_path, decryption_password)
}

pub fn restore_preview(
    paths: &WorkspacePaths,
    archive_path: &Path,
    decryption_password: Option<&str>,
) -> AppResult<RestorePreview> {
    build_restore_preview(paths, archive_path, decryption_password)
}

pub fn restore_execute(
    app: &AppHandle,
    database: &Database,
    paths: &WorkspacePaths,
    coord: &BackupCoordinator,
    input: RestoreExecuteInput,
) -> AppResult<RestoreExecuteResult> {
    if !input.confirm_replace {
        return Err(AppError::validation(
            "restore requires confirm_replace=true after reviewing the preview",
        ));
    }
    coord.begin()?;
    let archive_path = PathBuf::from(&input.archive_path);
    let scope = input.scope.clone().unwrap_or_default();
    let pwd = input.decryption_password.as_deref();
    let preview = build_restore_preview(paths, &archive_path, pwd)?;

    let safety = create_full_backup_inner(
        app,
        database,
        paths,
        &coord.cancel,
        CreateBackupInput {
            destination_dir: paths.backups.display().to_string(),
            description: Some("Automatic pre-restore safety backup".into()),
            backup_type: Some("pre_restore".into()),
            ui_preferences_json: None,
            parent_archive_path: None,
            encryption_password: None,
        },
    )?;

    let stage = extract_to_staging(
        &archive_path,
        paths,
        &preview.manifest,
        &coord.cancel,
        pwd,
        &scope,
    )?;
    queue_pending_restore(
        paths,
        &PendingRestore {
            archive_path: archive_path.display().to_string(),
            staging_dir: stage.display().to_string(),
            safety_backup_path: Some(safety.archive_path),
            scope: Some(scope),
        },
    )?;
    coord.finish();

    Ok(RestoreExecuteResult {
        success: true,
        message:
            "Restore queued. Restart MyHobonichi to apply the backup and reload the workspace."
                .into(),
        safety_backup_path: Some(safety.archive_path),
        requires_restart: true,
    })
}

pub fn pre_migration_safety_backup(
    paths: &WorkspacePaths,
    conn: &Connection,
) -> AppResult<Option<PathBuf>> {
    if migrations::pending_versions(conn)?.is_empty() {
        return Ok(None);
    }
    let cancel = AtomicBool::new(false);
    let staging = paths.meta.join("backup-staging").join("pre-migration");
    std::fs::create_dir_all(&staging)?;
    let db_snapshot = staging.join("hobonichi.db");
    backup_database_to_file(conn, &db_snapshot)?;
    let dest_dir = paths.backups.join("pre-migration");
    std::fs::create_dir_all(&dest_dir)?;
    let id = Uuid::new_v4().to_string();
    let archive_path = dest_dir.join(format!("MyHobonichi-backup-{id}.zip"));
    let applied = migrations::list_applied(conn)?;
    let settings = repo::export_workspace_settings_json(conn)?;
    let mut manifest = BackupManifest {
        format_version: BACKUP_FORMAT_VERSION,
        backup_id: id,
        backup_type: "pre_migration".into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        schema_versions: applied,
        created_at: Utc::now().to_rfc3339(),
        description: Some("Automatic backup before schema migration".into()),
        completion_status: "in_progress".into(),
        encrypted: false,
        parent_backup_id: None,
        chain_root_id: None,
        workspace_root_hint: Some(paths.root.display().to_string()),
        files: Vec::new(),
        excluded: Vec::new(),
    };
    let managed_roots = [
        ("notes", paths.notes.as_path()),
        ("sql", paths.sql.as_path()),
        ("journal", paths.journal.as_path()),
        ("attachments", paths.attachments.as_path()),
    ];
    let managed = collect_managed_files(&managed_roots, &cancel)?;
    build_zip(
        &archive_path,
        &mut manifest,
        &db_snapshot,
        &settings,
        None,
        &managed,
        &cancel,
    )?;
    let verify = verify_archive(&archive_path, None);
    if !verify.passed {
        return Err(AppError::msg("pre-migration backup verification failed"));
    }
    write_sidecar(&archive_path, &manifest)?;
    Ok(Some(archive_path))
}

pub fn workspace_health(
    paths: &WorkspacePaths,
    database: Option<&Database>,
) -> WorkspaceHealthReport {
    let mut missing = Vec::new();
    for (label, dir) in [
        ("notes", &paths.notes),
        ("sql", &paths.sql),
        ("journal", &paths.journal),
        ("attachments", &paths.attachments),
    ] {
        if !dir.is_dir() {
            missing.push(label.into());
        }
    }

    let db_exists = paths.database_exists();
    let mut integrity_ok = None;
    let mut db_error = None;
    let mut applied = Vec::new();

    if let Some(db) = database {
        if let Ok(v) = db.with_conn(integrity_check) {
            integrity_ok = Some(v);
        }
        if let Ok(m) = db.applied_migrations() {
            applied = m;
        }
    } else if db_exists {
        match Connection::open(&paths.database) {
            Ok(conn) => {
                integrity_ok = integrity_check(&conn).ok();
                applied = migrations::list_applied(&conn).unwrap_or_default();
            }
            Err(err) => db_error = Some(err.to_string()),
        }
    }

    let recovery = !db_exists || integrity_ok == Some(false) || db_error.is_some();

    WorkspaceHealthReport {
        workspace_root: paths.root.display().to_string(),
        database_exists: db_exists,
        database_integrity_ok: integrity_ok,
        database_error: db_error,
        applied_migrations: applied,
        missing_directories: missing,
        recovery_recommended: recovery,
    }
}

pub fn automation_overview(database: &Database) -> AppResult<crate::features::backup::models::BackupAutomationOverview> {
    database.with_conn(|conn| {
        Ok(crate::features::backup::models::BackupAutomationOverview {
            schedule: crate::features::backup::config_repo::get_schedule(conn)?,
            retention: crate::features::backup::config_repo::get_retention(conn)?,
            destinations: crate::features::backup::config_repo::list_destinations(conn)?,
        })
    })
}

pub fn poll_scheduler(
    app: &AppHandle,
    database: &Database,
    paths: &WorkspacePaths,
    coord: &BackupCoordinator,
    startup: bool,
    ui_preferences_json: Option<String>,
) -> AppResult<crate::features::backup::models::SchedulerPollResult> {
    if coord.in_progress.load(std::sync::atomic::Ordering::SeqCst) {
        return Ok(crate::features::backup::models::SchedulerPollResult {
            ran: false,
            backups: Vec::new(),
            retention_deleted: Vec::new(),
            errors: Vec::new(),
        });
    }

    let (schedule, destinations, retention) = database.with_conn(|conn| {
        Ok((
            crate::features::backup::config_repo::get_schedule(conn)?,
            crate::features::backup::config_repo::list_destinations(conn)?,
            crate::features::backup::config_repo::get_retention(conn)?,
        ))
    })?;

    let due = if startup {
        crate::features::backup::scheduler::startup_catchup_due(&schedule)
    } else {
        crate::features::backup::scheduler::schedule_due(&schedule, chrono::Local::now())
    };

    if !due {
        return Ok(crate::features::backup::models::SchedulerPollResult {
            ran: false,
            backups: Vec::new(),
            retention_deleted: Vec::new(),
            errors: Vec::new(),
        });
    }

    let enabled_dests: Vec<_> = destinations.into_iter().filter(|d| d.enabled).collect();
    if enabled_dests.is_empty() {
        return Ok(crate::features::backup::models::SchedulerPollResult {
            ran: false,
            backups: Vec::new(),
            retention_deleted: Vec::new(),
            errors: vec!["no enabled backup destinations".into()],
        });
    }

    let mut backups = Vec::new();
    let mut errors = Vec::new();
    let mut any_success = false;

    for dest in &enabled_dests {
        match create_full_backup(
            app,
            database,
            paths,
            coord,
            CreateBackupInput {
                destination_dir: dest.path.clone(),
                description: Some(format!("Scheduled backup ({})", schedule.frequency)),
                backup_type: Some("scheduled".into()),
                ui_preferences_json: ui_preferences_json.clone(),
                parent_archive_path: None,
                encryption_password: None,
            },
        ) {
            Ok(record) => {
                any_success = true;
                backups.push(record);
            }
            Err(err) => errors.push(format!("{}: {err}", dest.path)),
        }
    }

    let _ = database.with_conn(|conn| {
        crate::features::backup::config_repo::touch_schedule_run(conn, any_success)
    });

    let mut retention_deleted = Vec::new();
    if any_success && retention.enabled {
        let dest_paths: Vec<String> = enabled_dests.iter().map(|d| d.path.clone()).collect();
        match database.with_conn(|conn| {
            crate::features::backup::retention::apply_retention(conn, &dest_paths, &retention, false)
        }) {
            Ok(result) => retention_deleted = result.deleted_paths,
            Err(err) => errors.push(format!("retention: {err}")),
        }
    }

    Ok(crate::features::backup::models::SchedulerPollResult {
        ran: true,
        backups,
        retention_deleted,
        errors,
    })
}

pub fn run_on_exit_backup(
    app: &AppHandle,
    database: &Database,
    paths: &WorkspacePaths,
    coord: &BackupCoordinator,
    ui_preferences_json: Option<String>,
) -> AppResult<Option<BackupRecord>> {
    let schedule = database.with_conn(crate::features::backup::config_repo::get_schedule)?;
    if !schedule.enabled || !schedule.run_on_exit {
        return Ok(None);
    }
    let destinations = database.with_conn(crate::features::backup::config_repo::list_destinations)?;
    let Some(dest) = destinations.into_iter().find(|d| d.enabled) else {
        return Ok(None);
    };
    let record = create_full_backup(
        app,
        database,
        paths,
        coord,
        CreateBackupInput {
            destination_dir: dest.path,
            description: Some("Backup on exit".into()),
            backup_type: Some("on_exit".into()),
            ui_preferences_json,
            parent_archive_path: None,
            encryption_password: None,
        },
    )?;
    let _ = database.with_conn(|conn| {
        crate::features::backup::config_repo::touch_schedule_run(conn, true)
    });
    Ok(Some(record))
}

pub fn retention_preview(
    database: &Database,
) -> AppResult<crate::features::backup::models::RetentionPreviewResult> {
    let (retention, destinations) = database.with_conn(|conn| {
        Ok((
            crate::features::backup::config_repo::get_retention(conn)?,
            crate::features::backup::config_repo::list_destinations(conn)?,
        ))
    })?;
    let paths: Vec<String> = destinations.into_iter().map(|d| d.path).collect();
    database.with_conn(|conn| crate::features::backup::retention::preview_retention(conn, &paths, &retention))
}

pub fn retention_apply(database: &Database) -> AppResult<crate::features::backup::models::RetentionApplyResult> {
    let (retention, destinations) = database.with_conn(|conn| {
        Ok((
            crate::features::backup::config_repo::get_retention(conn)?,
            crate::features::backup::config_repo::list_destinations(conn)?,
        ))
    })?;
    let paths: Vec<String> = destinations.into_iter().map(|d| d.path).collect();
    database.with_conn(|conn| crate::features::backup::retention::apply_retention(conn, &paths, &retention, false))
}

pub fn integrity_report(paths: &WorkspacePaths, database: &Database) -> crate::features::backup::models::IntegrityReport {
    crate::features::backup::integrity::run_integrity_report(paths, database)
}

#[cfg(test)]
mod disaster_recovery_tests {
    use super::*;
    use crate::core::paths::WorkspacePaths;
    use crate::db::connection::Database;
    use crate::features::backup::restore::activate_staged_workspace;
    use tempfile::tempdir;

    fn noop_progress(_stage: &str, _a: u64, _b: u64) {}

    #[test]
    fn full_backup_restore_roundtrip() {
        let tmp = tempdir().expect("tempdir");
        let root = tmp.path().join("workspace");
        let paths = WorkspacePaths::new(root.clone());
        paths.ensure_directories().expect("dirs");
        std::fs::write(paths.notes.join("seed.md"), "# hello\n").expect("note");

        let database = Database::open(&paths).expect("db");
        let backup_dir = tmp.path().join("backups");
        let cancel = AtomicBool::new(false);

        let record = create_full_backup_inner_no_app(
            &database,
            &paths,
            &cancel,
            CreateBackupInput {
                destination_dir: backup_dir.display().to_string(),
                description: Some("DR test".into()),
                backup_type: Some("full".into()),
                ui_preferences_json: None,
                parent_archive_path: None,
                encryption_password: None,
            },
        )
        .expect("backup");

        let verify = verify_archive(Path::new(&record.archive_path), None);
        assert!(verify.passed, "{:?}", verify.errors);

        let restore_root = tmp.path().join("restored");
        let restore_paths = WorkspacePaths::new(restore_root);
        restore_paths.ensure_directories().expect("dirs");

        let manifest =
            read_manifest_for_archive(Path::new(&record.archive_path), None).expect("manifest");
        let scope = RestoreScope::default();
        let stage = extract_to_staging(
            Path::new(&record.archive_path),
            &restore_paths,
            &manifest,
            &cancel,
            None,
            &scope,
        )
        .expect("stage");
        activate_staged_workspace(&restore_paths, &stage, &scope).expect("activate");

        let restored_db = Database::open(&restore_paths).expect("open restored");
        assert!(restored_db.with_conn(|conn| integrity_check(conn)).unwrap());
        assert!(restore_paths.notes.join("seed.md").is_file());
    }

    fn create_full_backup_inner_no_app(
        database: &Database,
        paths: &WorkspacePaths,
        cancel: &AtomicBool,
        input: CreateBackupInput,
    ) -> AppResult<BackupRecord> {
        let staging = paths.meta.join("backup-staging").join("test");
        std::fs::create_dir_all(&staging)?;
        let db_snapshot = staging.join("hobonichi.db");
        let dest_dir = PathBuf::from(&input.destination_dir);
        std::fs::create_dir_all(&dest_dir)?;
        let backup_id = Uuid::new_v4().to_string();
        let archive_path = dest_dir.join(format!("MyHobonichi-backup-{backup_id}.zip"));

        let (schema_versions, settings_json) = database.with_conn(|conn| {
            let versions = migrations::list_applied(conn)?;
            let settings = repo::export_workspace_settings_json(conn)?;
            Ok((versions, settings))
        })?;
        database.with_conn(|conn| backup_database_to_file(conn, &db_snapshot))?;

        let mut manifest = BackupManifest {
            format_version: BACKUP_FORMAT_VERSION,
            backup_id: backup_id.clone(),
            backup_type: "full".into(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            schema_versions,
            created_at: Utc::now().to_rfc3339(),
            description: input.description.clone(),
            completion_status: "in_progress".to_string(),
            encrypted: false,
            parent_backup_id: None,
            chain_root_id: None,
            workspace_root_hint: None,
            files: Vec::new(),
            excluded: Vec::new(),
        };
        let managed = collect_managed_files(
            &[
                ("notes", paths.notes.as_path()),
                ("sql", paths.sql.as_path()),
                ("journal", paths.journal.as_path()),
                ("attachments", paths.attachments.as_path()),
            ],
            cancel,
        )?;
        let encrypt = input
            .encryption_password
            .as_ref()
            .is_some_and(|p| !p.trim().is_empty());
        manifest.encrypted = encrypt;
        let zip_work_path = if encrypt {
            archive_path.with_extension("zip.plain.part")
        } else {
            archive_path.clone()
        };
        build_zip(
            &zip_work_path,
            &mut manifest,
            &db_snapshot,
            &settings_json,
            None,
            &managed,
            cancel,
        )?;
        let verify = verify_archive(&zip_work_path, None);
        if !verify.passed {
            return Err(AppError::msg(format!(
                "backup verification failed: {}",
                verify.errors.join("; ")
            )));
        }
        if encrypt {
            let pwd = input.encryption_password.as_deref().unwrap_or_default();
            encrypt_file(&zip_work_path, &archive_path, pwd)?;
            let _ = std::fs::remove_file(&zip_work_path);
        }
        write_sidecar(&archive_path, &manifest)?;
        Ok(BackupRecord {
            id: backup_id,
            archive_path: archive_path.display().to_string(),
            backup_type: "full".into(),
            app_version: manifest.app_version,
            schema_version: manifest.schema_versions.last().cloned().unwrap_or_default(),
            created_at: manifest.created_at,
            description: manifest.description,
            file_count: manifest.files.len() as u64,
            total_bytes: std::fs::metadata(&archive_path).map(|m| m.len()).unwrap_or(0),
            verification_status: "passed".into(),
            pinned: false,
            encrypted: encrypt,
        })
    }

    #[test]
    fn encrypted_backup_restore_roundtrip() {
        let tmp = tempdir().expect("tempdir");
        let root = tmp.path().join("workspace");
        let paths = WorkspacePaths::new(root.clone());
        paths.ensure_directories().expect("dirs");
        std::fs::write(paths.notes.join("secret.md"), "# encrypted\n").expect("note");

        let database = Database::open(&paths).expect("db");
        let backup_dir = tmp.path().join("backups");
        let cancel = AtomicBool::new(false);
        let pwd = "phase-9c-test-pass";

        let record = create_full_backup_inner_no_app(
            &database,
            &paths,
            &cancel,
            CreateBackupInput {
                destination_dir: backup_dir.display().to_string(),
                description: Some("encrypted DR".into()),
                backup_type: Some("full".into()),
                ui_preferences_json: None,
                parent_archive_path: None,
                encryption_password: Some(pwd.into()),
            },
        )
        .expect("backup");

        assert!(record.encrypted);
        let verify = verify_archive(Path::new(&record.archive_path), Some(pwd));
        assert!(verify.passed, "{:?}", verify.errors);

        let restore_root = tmp.path().join("restored-enc");
        let restore_paths = WorkspacePaths::new(restore_root);
        restore_paths.ensure_directories().expect("dirs");

        let manifest =
            read_manifest_for_archive(Path::new(&record.archive_path), Some(pwd)).expect("manifest");
        let scope = RestoreScope::default();
        let stage = extract_to_staging(
            Path::new(&record.archive_path),
            &restore_paths,
            &manifest,
            &cancel,
            Some(pwd),
            &scope,
        )
        .expect("stage");
        activate_staged_workspace(&restore_paths, &stage, &scope).expect("activate");
        assert!(restore_paths.notes.join("secret.md").is_file());
    }
}
