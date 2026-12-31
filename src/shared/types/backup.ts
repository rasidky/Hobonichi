export interface BackupRecord {
  id: string;
  archivePath: string;
  backupType: string;
  appVersion: string;
  schemaVersion: string;
  createdAt: string;
  description?: string;
  fileCount: number;
  totalBytes: number;
  verificationStatus: string;
  pinned: boolean;
  encrypted: boolean;
}

export interface BackupOverview {
  lastSuccessfulAt?: string;
  lastVerifiedAt?: string;
  lastBackup?: BackupRecord;
  backupInProgress: boolean;
}

export interface CreateBackupInput {
  destinationDir: string;
  description?: string;
  backupType?: string;
  uiPreferencesJson?: string;
  parentArchivePath?: string;
  encryptionPassword?: string;
}

export interface RestoreScope {
  database: boolean;
  notes: boolean;
  sql: boolean;
  journal: boolean;
  attachments: boolean;
  workspaceSettings: boolean;
  uiPreferences: boolean;
}

export const fullRestoreScope = (): RestoreScope => ({
  database: true,
  notes: true,
  sql: true,
  journal: true,
  attachments: true,
  workspaceSettings: true,
  uiPreferences: true,
});

export interface VerifyBackupResult {
  archivePath: string;
  passed: boolean;
  errors: string[];
}

export interface RestorePreview {
  archivePath: string;
  requiredBytes: number;
  warnings: string[];
  requiresDecryptionPassword: boolean;
  incrementalChainLength: number;
  manifest: {
    backupId: string;
    appVersion: string;
    schemaVersions: string[];
    createdAt: string;
    description?: string;
    fileCount?: number;
  };
}

export interface RestoreExecuteInput {
  archivePath: string;
  confirmReplace: boolean;
  scope?: RestoreScope;
  decryptionPassword?: string;
}

export interface VerifyBackupInput {
  archivePath: string;
  decryptionPassword?: string;
}

export interface RestoreExecuteResult {
  success: boolean;
  message: string;
  safetyBackupPath?: string;
  requiresRestart: boolean;
}

export interface WorkspaceHealthReport {
  workspaceRoot: string;
  databaseExists: boolean;
  databaseIntegrityOk?: boolean;
  databaseError?: string;
  appliedMigrations: string[];
  missingDirectories: string[];
  recoveryRecommended: boolean;
}

export interface BackupProgressEvent {
  stage: string;
  filesDone: number;
  bytesDone: number;
}

export interface BackupDestination {
  id: string;
  path: string;
  label?: string;
  enabled: boolean;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface UpsertBackupDestinationInput {
  id?: string;
  path: string;
  label?: string;
  enabled: boolean;
  sortOrder: number;
}

export interface BackupSchedule {
  id: string;
  enabled: boolean;
  frequency: string;
  weekdays: number[];
  dayOfMonth?: number;
  intervalHours?: number;
  runOnExit: boolean;
  runMissedOnStartup: boolean;
  notifyOnSuccess: boolean;
  notifyOnFailure: boolean;
  lastRunAt?: string;
  lastSuccessAt?: string;
  updatedAt: string;
}

export interface UpdateBackupScheduleInput {
  enabled: boolean;
  frequency: string;
  weekdays?: number[];
  dayOfMonth?: number;
  intervalHours?: number;
  runOnExit: boolean;
  runMissedOnStartup: boolean;
  notifyOnSuccess: boolean;
  notifyOnFailure: boolean;
}

export interface BackupRetentionPolicy {
  id: string;
  enabled: boolean;
  keepRecentCount: number;
  keepDailyDays: number;
  keepWeeklyWeeks: number;
  keepMonthlyMonths: number;
  maxTotalBytes?: number;
  updatedAt: string;
}

export interface UpdateBackupRetentionInput {
  enabled: boolean;
  keepRecentCount: number;
  keepDailyDays: number;
  keepWeeklyWeeks: number;
  keepMonthlyMonths: number;
  maxTotalBytes?: number;
}

export interface BackupAutomationOverview {
  schedule: BackupSchedule;
  retention: BackupRetentionPolicy;
  destinations: BackupDestination[];
}

export interface RetentionPreviewResult {
  items: { archivePath: string; bytes: number; reason: string }[];
  totalBytes: number;
}

export interface SchedulerPollResult {
  ran: boolean;
  backups: BackupRecord[];
  retentionDeleted: string[];
  errors: string[];
}

export interface IntegrityFinding {
  severity: string;
  code: string;
  message: string;
  suggestion?: string;
}

export interface IntegrityReport {
  findings: IntegrityFinding[];
  checksPassed: number;
  checksFailed: number;
}

export interface WorkspaceRootConfig {
  workspaceRoot: string;
  defaultRoot: string;
  isOverridden: boolean;
}

export interface SetWorkspaceRootInput {
  workspaceRoot: string;
}
