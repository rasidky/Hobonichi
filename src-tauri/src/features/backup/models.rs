use serde::{Deserialize, Serialize};

use crate::features::backup::manifest::BackupManifest;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupProgressEvent {
    pub stage: String,
    pub files_done: u64,
    pub bytes_done: u64,
    pub files_total: Option<u64>,
    pub bytes_total: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBackupInput {
    pub destination_dir: String,
    pub description: Option<String>,
    pub backup_type: Option<String>,
    pub ui_preferences_json: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_archive_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encryption_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RestoreScope {
    #[serde(default = "default_true")]
    pub database: bool,
    #[serde(default = "default_true")]
    pub notes: bool,
    #[serde(default = "default_true")]
    pub sql: bool,
    #[serde(default = "default_true")]
    pub journal: bool,
    #[serde(default = "default_true")]
    pub attachments: bool,
    #[serde(default = "default_true")]
    pub workspace_settings: bool,
    #[serde(default = "default_true")]
    pub ui_preferences: bool,
}

fn default_true() -> bool {
    true
}

impl RestoreScope {
    pub fn is_full(&self) -> bool {
        self.database
            && self.notes
            && self.sql
            && self.journal
            && self.attachments
            && self.workspace_settings
            && self.ui_preferences
    }

    pub fn to_zip_prefixes(&self) -> Vec<String> {
        let mut paths = Vec::new();
        if self.database {
            paths.push("database".into());
        }
        if self.notes {
            paths.push("files/notes".into());
        }
        if self.sql {
            paths.push("files/sql".into());
        }
        if self.journal {
            paths.push("files/journal".into());
        }
        if self.attachments {
            paths.push("files/attachments".into());
        }
        if self.workspace_settings {
            paths.push("meta/workspace_settings.json".into());
        }
        if self.ui_preferences {
            paths.push("meta/ui_preferences.json".into());
        }
        paths
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRecord {
    pub id: String,
    pub archive_path: String,
    pub backup_type: String,
    pub app_version: String,
    pub schema_version: String,
    pub created_at: String,
    pub description: Option<String>,
    pub file_count: u64,
    pub total_bytes: u64,
    pub verification_status: String,
    pub pinned: bool,
    pub encrypted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupOverview {
    pub last_successful_at: Option<String>,
    pub last_verified_at: Option<String>,
    pub last_backup: Option<BackupRecord>,
    pub backup_in_progress: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyBackupResult {
    pub archive_path: String,
    pub passed: bool,
    pub errors: Vec<String>,
    pub manifest: Option<BackupManifest>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePreview {
    pub archive_path: String,
    pub manifest: BackupManifest,
    pub required_bytes: u64,
    pub warnings: Vec<String>,
    pub requires_decryption_password: bool,
    pub incremental_chain_length: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreExecuteInput {
    pub archive_path: String,
    pub confirm_replace: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<RestoreScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decryption_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyBackupInput {
    pub archive_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decryption_password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreExecuteResult {
    pub success: bool,
    pub message: String,
    pub safety_backup_path: Option<String>,
    pub requires_restart: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceHealthReport {
    pub workspace_root: String,
    pub database_exists: bool,
    pub database_integrity_ok: Option<bool>,
    pub database_error: Option<String>,
    pub applied_migrations: Vec<String>,
    pub missing_directories: Vec<String>,
    pub recovery_recommended: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupDestination {
    pub id: String,
    pub path: String,
    pub label: Option<String>,
    pub enabled: bool,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertBackupDestinationInput {
    pub id: Option<String>,
    pub path: String,
    pub label: Option<String>,
    pub enabled: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSchedule {
    pub id: String,
    pub enabled: bool,
    pub frequency: String,
    pub weekdays: Vec<u8>,
    pub day_of_month: Option<u32>,
    pub interval_hours: Option<u32>,
    pub run_on_exit: bool,
    pub run_missed_on_startup: bool,
    pub notify_on_success: bool,
    pub notify_on_failure: bool,
    pub last_run_at: Option<String>,
    pub last_success_at: Option<String>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBackupScheduleInput {
    pub enabled: bool,
    pub frequency: String,
    pub weekdays: Option<Vec<u8>>,
    pub day_of_month: Option<u32>,
    pub interval_hours: Option<u32>,
    pub run_on_exit: bool,
    pub run_missed_on_startup: bool,
    pub notify_on_success: bool,
    pub notify_on_failure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRetentionPolicy {
    pub id: String,
    pub enabled: bool,
    pub keep_recent_count: u32,
    pub keep_daily_days: u32,
    pub keep_weekly_weeks: u32,
    pub keep_monthly_months: u32,
    pub max_total_bytes: Option<u64>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBackupRetentionInput {
    pub enabled: bool,
    pub keep_recent_count: u32,
    pub keep_daily_days: u32,
    pub keep_weekly_weeks: u32,
    pub keep_monthly_months: u32,
    pub max_total_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetentionPreviewItem {
    pub archive_path: String,
    pub bytes: u64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetentionPreviewResult {
    pub items: Vec<RetentionPreviewItem>,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetentionApplyResult {
    pub deleted_paths: Vec<String>,
    pub freed_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulerPollResult {
    pub ran: bool,
    pub backups: Vec<BackupRecord>,
    pub retention_deleted: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityFinding {
    pub severity: String,
    pub code: String,
    pub message: String,
    pub suggestion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrityReport {
    pub findings: Vec<IntegrityFinding>,
    pub checks_passed: u32,
    pub checks_failed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceRootConfig {
    pub workspace_root: String,
    pub default_root: String,
    pub is_overridden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetWorkspaceRootInput {
    pub workspace_root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupAutomationOverview {
    pub schedule: BackupSchedule,
    pub retention: BackupRetentionPolicy,
    pub destinations: Vec<BackupDestination>,
}