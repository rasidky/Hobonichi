import { invoke } from "@tauri-apps/api/core";
import { localDateIso } from "@/features/tasks/api/tasksApi";
import type {
  ArchiveDailyScriptsResult,
  CreateScriptInput,
  CreateSqlFolderInput,
  DashboardSqlStats,
  ListScriptsInput,
  MoveScriptInput,
  RenameSqlFolderInput,
  SaveScriptInput,
  ScriptDetail,
  ScriptFlagsInput,
  ScriptSummary,
  ScriptVersionDetail,
  ScriptVersionSummary,
  SetScriptTagsInput,
  SqlArchiveDailyReport,
  SqlExportResult,
  SqlFolder,
  SqlImportResult,
  SqlSearchResult,
  SqlTemplate,
} from "@/shared/types/sql";

export function listSqlFolders(): Promise<SqlFolder[]> {
  return invoke<SqlFolder[]>("sql_folders_list");
}

export function createSqlFolder(input: CreateSqlFolderInput): Promise<SqlFolder> {
  return invoke<SqlFolder>("sql_folders_create", { input });
}

export function renameSqlFolder(input: RenameSqlFolderInput): Promise<SqlFolder> {
  return invoke<SqlFolder>("sql_folders_rename", { input });
}

export function deleteSqlFolder(id: string): Promise<void> {
  return invoke<void>("sql_folders_delete", { id });
}

export function listScripts(input: ListScriptsInput = {}): Promise<ScriptSummary[]> {
  return invoke<ScriptSummary[]>("sql_list", { input });
}

export function getScript(id: string): Promise<ScriptDetail> {
  return invoke<ScriptDetail>("sql_get", { id });
}

export function createScript(input: CreateScriptInput): Promise<ScriptDetail> {
  return invoke<ScriptDetail>("sql_create", { input });
}

export function saveScript(input: SaveScriptInput): Promise<ScriptDetail> {
  return invoke<ScriptDetail>("sql_save", { input });
}

export function moveScript(input: MoveScriptInput): Promise<ScriptSummary> {
  return invoke<ScriptSummary>("sql_move", { input });
}

export function setScriptFlags(input: ScriptFlagsInput): Promise<ScriptSummary> {
  return invoke<ScriptSummary>("sql_set_flags", { input });
}

export function trashScript(id: string): Promise<void> {
  return invoke<void>("sql_trash", { id });
}

export function restoreScript(id: string): Promise<void> {
  return invoke<void>("sql_restore", { id });
}

export function purgeScript(id: string): Promise<void> {
  return invoke<void>("sql_purge", { id });
}

export function duplicateScript(id: string): Promise<ScriptDetail> {
  return invoke<ScriptDetail>("sql_duplicate", { id });
}

export function setScriptTags(input: SetScriptTagsInput): Promise<ScriptSummary> {
  return invoke<ScriptSummary>("sql_set_tags", { input });
}

export function searchScripts(query: string): Promise<SqlSearchResult> {
  return invoke<SqlSearchResult>("sql_search", { query });
}

export function importSqlFiles(files: string[]): Promise<SqlImportResult> {
  return invoke<SqlImportResult>("sql_import", { files });
}

export function exportScript(id: string, destinationPath: string): Promise<SqlExportResult> {
  return invoke<SqlExportResult>("sql_export", {
    input: { id, destinationPath },
  });
}

export function exportScripts(ids: string[], destinationDir: string): Promise<SqlExportResult> {
  return invoke<SqlExportResult>("sql_export_many", {
    input: { ids, destinationDir },
  });
}

export function listScriptVersions(scriptId: string): Promise<ScriptVersionSummary[]> {
  return invoke<ScriptVersionSummary[]>("sql_list_versions", { scriptId });
}

export function getScriptVersion(id: string): Promise<ScriptVersionDetail> {
  return invoke<ScriptVersionDetail>("sql_get_version", { id });
}

export function restoreScriptVersion(scriptId: string, versionId: string): Promise<ScriptDetail> {
  return invoke<ScriptDetail>("sql_restore_version", {
    input: { scriptId, versionId },
  });
}

export function listSqlTemplates(): Promise<SqlTemplate[]> {
  return invoke<SqlTemplate[]>("sql_templates_list");
}

export function createSqlTemplate(input: {
  name: string;
  description?: string;
  bodyTemplate: string;
  dialect?: string;
  dbVersion?: string | null;
}): Promise<SqlTemplate> {
  return invoke<SqlTemplate>("sql_templates_create", { input });
}

export function updateSqlTemplate(input: {
  id: string;
  name: string;
  description: string;
  bodyTemplate: string;
  dialect: string;
  dbVersion?: string | null;
}): Promise<void> {
  return invoke<void>("sql_templates_update", { input });
}

export function deleteSqlTemplate(id: string): Promise<void> {
  return invoke<void>("sql_templates_delete", { id });
}

export function duplicateSqlTemplate(id: string): Promise<SqlTemplate> {
  return invoke<SqlTemplate>("sql_templates_duplicate", { id });
}

export function createScriptFromTemplate(
  templateId: string,
  options?: { title?: string; folderId?: string | null },
  clientLocalDate = localDateIso(),
): Promise<ScriptDetail> {
  return invoke<ScriptDetail>("sql_create_from_template", {
    input: {
      templateId,
      title: options?.title,
      folderId: options?.folderId ?? undefined,
    },
    clientLocalDate,
  });
}

export function listSqlArchiveReports(): Promise<SqlArchiveDailyReport[]> {
  return invoke<SqlArchiveDailyReport[]>("sql_list_archive_reports");
}

export function archiveDailyScripts(
  clientLocalDate = localDateIso(),
): Promise<ArchiveDailyScriptsResult> {
  return invoke<ArchiveDailyScriptsResult>("sql_archive_daily", {
    input: { clientLocalDate },
  });
}

export function unarchiveScript(id: string): Promise<ScriptSummary> {
  return invoke<ScriptSummary>("sql_unarchive", { id });
}

export function linkScriptNote(scriptId: string, noteId: string): Promise<void> {
  return invoke<void>("sql_link_note", { input: { scriptId, noteId } });
}

export function unlinkScriptNote(scriptId: string, noteId: string): Promise<void> {
  return invoke<void>("sql_unlink_note", { input: { scriptId, noteId } });
}

export function linkScriptTask(scriptId: string, taskId: string): Promise<void> {
  return invoke<void>("sql_link_task", { input: { scriptId, taskId } });
}

export function unlinkScriptTask(scriptId: string, taskId: string): Promise<void> {
  return invoke<void>("sql_unlink_task", { input: { scriptId, taskId } });
}

export function dashboardSqlStats(): Promise<DashboardSqlStats> {
  return invoke<DashboardSqlStats>("dashboard_sql_stats");
}