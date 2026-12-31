import { invoke } from "@tauri-apps/api/core";
import type {
  BackupAutomationOverview,
  BackupDestination,
  BackupOverview,
  BackupRecord,
  BackupRetentionPolicy,
  BackupSchedule,
  CreateBackupInput,
  IntegrityReport,
  RestoreExecuteInput,
  RestoreExecuteResult,
  RestorePreview,
  RetentionPreviewResult,
  SchedulerPollResult,
  SetWorkspaceRootInput,
  UpdateBackupRetentionInput,
  UpdateBackupScheduleInput,
  UpsertBackupDestinationInput,
  VerifyBackupInput,
  VerifyBackupResult,
  WorkspaceHealthReport,
  WorkspaceRootConfig,
} from "@/shared/types/backup";

export function backupOverview() {
  return invoke<BackupOverview>("backup_overview");
}

export function backupCreate(input: CreateBackupInput) {
  return invoke<BackupRecord>("backup_create", { input });
}

export function backupCancel() {
  return invoke<void>("backup_cancel");
}

export function backupList(directory?: string) {
  return invoke<BackupRecord[]>("backup_list", { directory: directory ?? null });
}

export function backupVerify(input: VerifyBackupInput) {
  return invoke<VerifyBackupResult>("backup_verify", { input });
}

export function backupSetPinned(id: string, pinned: boolean) {
  return invoke<void>("backup_set_pinned", { id, pinned });
}

export function backupDeleteHistory(id: string) {
  return invoke<void>("backup_delete_history", { id });
}

export function backupRevealInExplorer(archivePath: string) {
  return invoke<void>("backup_reveal_in_explorer", { archivePath });
}

export function backupRestorePreview(archivePath: string, decryptionPassword?: string) {
  return invoke<RestorePreview>("backup_restore_preview", {
    archivePath,
    decryptionPassword: decryptionPassword ?? null,
  });
}

export function backupRestoreExecute(input: RestoreExecuteInput) {
  return invoke<RestoreExecuteResult>("backup_restore_execute", { input });
}

export function backupWorkspaceHealth() {
  return invoke<WorkspaceHealthReport>("backup_workspace_health");
}

export function recoveryScanDirectory(directory: string) {
  return invoke<BackupRecord[]>("recovery_scan_directory", { directory });
}

export function backupAutomationOverview() {
  return invoke<BackupAutomationOverview>("backup_automation_overview");
}

export function backupDestinationsList() {
  return invoke<BackupDestination[]>("backup_destinations_list");
}

export function backupDestinationsUpsert(input: UpsertBackupDestinationInput) {
  return invoke<BackupDestination>("backup_destinations_upsert", { input });
}

export function backupDestinationsDelete(id: string) {
  return invoke<void>("backup_destinations_delete", { id });
}

export function backupScheduleGet() {
  return invoke<BackupSchedule>("backup_schedule_get");
}

export function backupScheduleUpdate(input: UpdateBackupScheduleInput) {
  return invoke<BackupSchedule>("backup_schedule_update", { input });
}

export function backupRetentionGet() {
  return invoke<BackupRetentionPolicy>("backup_retention_get");
}

export function backupRetentionUpdate(input: UpdateBackupRetentionInput) {
  return invoke<BackupRetentionPolicy>("backup_retention_update", { input });
}

export function backupRetentionPreview() {
  return invoke<RetentionPreviewResult>("backup_retention_preview");
}

export function backupRetentionApply() {
  return invoke<{ deletedPaths: string[]; freedBytes: number }>("backup_retention_apply");
}

export function backupPollScheduler(startup: boolean, uiPreferencesJson?: string) {
  return invoke<SchedulerPollResult>("backup_poll_scheduler", {
    startup,
    uiPreferencesJson: uiPreferencesJson ?? null,
  });
}

export function backupRunOnExit(uiPreferencesJson?: string) {
  return invoke<BackupRecord | null>("backup_run_on_exit", {
    uiPreferencesJson: uiPreferencesJson ?? null,
  });
}

export function backupIntegrityReport() {
  return invoke<IntegrityReport>("backup_integrity_report");
}

export function portabilityWorkspaceRootGet() {
  return invoke<WorkspaceRootConfig>("portability_workspace_root_get");
}

export function portabilityWorkspaceRootSet(input: SetWorkspaceRootInput) {
  return invoke<void>("portability_workspace_root_set", { input });
}

export function portabilityWorkspaceRootReset() {
  return invoke<void>("portability_workspace_root_reset");
}
