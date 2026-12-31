use std::path::PathBuf;

use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::core::error::CommandError;
use crate::features::backup::config_repo;
use crate::features::backup::models::{
    BackupAutomationOverview, BackupDestination, BackupOverview, BackupRecord, BackupRetentionPolicy,
    BackupSchedule, CreateBackupInput, IntegrityReport, RestoreExecuteInput, RestoreExecuteResult,
    RestorePreview, RetentionApplyResult, RetentionPreviewResult, SchedulerPollResult,
    SetWorkspaceRootInput, UpdateBackupRetentionInput, UpdateBackupScheduleInput,
    UpsertBackupDestinationInput, VerifyBackupInput, VerifyBackupResult, WorkspaceHealthReport,
    WorkspaceRootConfig,
};
use crate::features::backup::portability;
use crate::features::backup::repo;
use crate::features::backup::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn backup_overview(state: State<'_, AppState>) -> Result<BackupOverview, CommandError> {
    let ws = &state.workspace;
    service::backup_overview(&ws.database, &state.backup).map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_create(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CreateBackupInput,
) -> Result<BackupRecord, CommandError> {
    let ws = &state.workspace;
    service::create_full_backup(&app, &ws.database, &ws.paths, &state.backup, input)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_cancel(state: State<'_, AppState>) -> Result<(), CommandError> {
    service::cancel_backup(&state.backup);
    Ok(())
}

#[tauri::command]
pub fn backup_list(
    state: State<'_, AppState>,
    directory: Option<String>,
) -> Result<Vec<BackupRecord>, CommandError> {
    service::list_backups(&state.workspace.database, directory).map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_verify(
    state: State<'_, AppState>,
    input: VerifyBackupInput,
) -> Result<VerifyBackupResult, CommandError> {
    let result = service::verify_backup_file(
        PathBuf::from(&input.archive_path).as_path(),
        input.decryption_password.as_deref(),
    );
    if let Some(manifest) = &result.manifest {
        if result.passed {
            let _ = state.workspace.database.with_conn(|conn| {
                repo::update_verification(conn, &manifest.backup_id, "passed")
            });
        }
    }
    Ok(result)
}

#[tauri::command]
pub fn backup_set_pinned(
    state: State<'_, AppState>,
    id: String,
    pinned: bool,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| repo::set_pinned(conn, &id, pinned))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_delete_history(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| repo::delete_history(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_reveal_in_explorer(
    app: AppHandle,
    archive_path: String,
) -> Result<(), CommandError> {
    let path = PathBuf::from(archive_path);
    let open = path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());
    app.opener()
        .open_path(&open, None::<&str>)
        .map_err(|err| CommandError {
            code: "io_error".into(),
            message: err.to_string(),
        })
}

#[tauri::command]
pub fn backup_restore_preview(
    state: State<'_, AppState>,
    archive_path: String,
    decryption_password: Option<String>,
) -> Result<RestorePreview, CommandError> {
    service::restore_preview(
        &state.workspace.paths,
        PathBuf::from(archive_path).as_path(),
        decryption_password.as_deref(),
    )
    .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_restore_execute(
    app: AppHandle,
    state: State<'_, AppState>,
    input: RestoreExecuteInput,
) -> Result<RestoreExecuteResult, CommandError> {
    let ws = &state.workspace;
    service::restore_execute(&app, &ws.database, &ws.paths, &state.backup, input)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_workspace_health(state: State<'_, AppState>) -> Result<WorkspaceHealthReport, CommandError> {
    Ok(service::workspace_health(
        &state.workspace.paths,
        Some(&state.workspace.database),
    ))
}

#[tauri::command]
pub fn recovery_scan_directory(
    _state: State<'_, AppState>,
    directory: String,
) -> Result<Vec<BackupRecord>, CommandError> {
    service::list_backups(&_state.workspace.database, Some(directory)).map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_automation_overview(
    state: State<'_, AppState>,
) -> Result<BackupAutomationOverview, CommandError> {
    service::automation_overview(&state.workspace.database).map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_destinations_list(
    state: State<'_, AppState>,
) -> Result<Vec<BackupDestination>, CommandError> {
    state
        .workspace
        .database
        .with_conn(config_repo::list_destinations)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_destinations_upsert(
    state: State<'_, AppState>,
    input: UpsertBackupDestinationInput,
) -> Result<BackupDestination, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| config_repo::upsert_destination(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_destinations_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| config_repo::delete_destination(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_schedule_get(state: State<'_, AppState>) -> Result<BackupSchedule, CommandError> {
    state
        .workspace
        .database
        .with_conn(config_repo::get_schedule)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_schedule_update(
    state: State<'_, AppState>,
    input: UpdateBackupScheduleInput,
) -> Result<BackupSchedule, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| config_repo::update_schedule(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_retention_get(
    state: State<'_, AppState>,
) -> Result<BackupRetentionPolicy, CommandError> {
    state
        .workspace
        .database
        .with_conn(config_repo::get_retention)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_retention_update(
    state: State<'_, AppState>,
    input: UpdateBackupRetentionInput,
) -> Result<BackupRetentionPolicy, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| config_repo::update_retention(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_retention_preview(
    state: State<'_, AppState>,
) -> Result<RetentionPreviewResult, CommandError> {
    service::retention_preview(&state.workspace.database).map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_retention_apply(state: State<'_, AppState>) -> Result<RetentionApplyResult, CommandError> {
    service::retention_apply(&state.workspace.database).map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_poll_scheduler(
    app: AppHandle,
    state: State<'_, AppState>,
    startup: bool,
    ui_preferences_json: Option<String>,
) -> Result<SchedulerPollResult, CommandError> {
    let ws = &state.workspace;
    service::poll_scheduler(
        &app,
        &ws.database,
        &ws.paths,
        &state.backup,
        startup,
        ui_preferences_json,
    )
    .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_run_on_exit(
    app: AppHandle,
    state: State<'_, AppState>,
    ui_preferences_json: Option<String>,
) -> Result<Option<BackupRecord>, CommandError> {
    let ws = &state.workspace;
    service::run_on_exit_backup(&app, &ws.database, &ws.paths, &state.backup, ui_preferences_json)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn backup_integrity_report(state: State<'_, AppState>) -> Result<IntegrityReport, CommandError> {
    Ok(service::integrity_report(
        &state.workspace.paths,
        &state.workspace.database,
    ))
}

#[tauri::command]
pub fn portability_workspace_root_get(
    state: State<'_, AppState>,
) -> Result<WorkspaceRootConfig, CommandError> {
    Ok(portability::get_workspace_root_config(
        &state.app_data_dir,
        &state.workspace.paths.root,
    ))
}

#[tauri::command]
pub fn portability_workspace_root_set(
    state: State<'_, AppState>,
    input: SetWorkspaceRootInput,
) -> Result<(), CommandError> {
    portability::set_workspace_root(
        &state.app_data_dir,
        std::path::Path::new(&input.workspace_root),
    )
    .map_err(CommandError::from)
}

#[tauri::command]
pub fn portability_workspace_root_reset(state: State<'_, AppState>) -> Result<(), CommandError> {
    portability::clear_workspace_root_override(&state.app_data_dir).map_err(CommandError::from)
}