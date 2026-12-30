import { invoke } from "@tauri-apps/api/core";
import type {
  DashboardFileStats,
  FileDetail,
  FileExportResult,
  FileFolder,
  FilePreview,
  FileSearchResult,
  FileSummary,
  ImportDirectoryInput,
  ImportFilesInput,
  ImportFilesResult,
  ListFilesInput,
  UpdateFileInput,
} from "@/shared/types/files";

export function listFileFolders(): Promise<FileFolder[]> {
  return invoke<FileFolder[]>("file_folders_list");
}

export function createFileFolder(input: { name: string; parentId?: string | null }): Promise<FileFolder> {
  return invoke<FileFolder>("file_folders_create", { input });
}

export function renameFileFolder(input: { id: string; name: string }): Promise<FileFolder> {
  return invoke<FileFolder>("file_folders_rename", { input });
}

export function deleteFileFolder(id: string): Promise<void> {
  return invoke<void>("file_folders_delete", { id });
}

export function listFiles(input: ListFilesInput = {}): Promise<FileSummary[]> {
  return invoke<FileSummary[]>("files_list", { input });
}

export function getFile(id: string): Promise<FileDetail> {
  return invoke<FileDetail>("files_get", { id });
}

export function updateFile(input: UpdateFileInput): Promise<FileSummary> {
  return invoke<FileSummary>("files_update", { input });
}

export function trashFile(id: string): Promise<void> {
  return invoke<void>("files_trash", { id });
}

export function restoreFile(id: string): Promise<FileSummary> {
  return invoke<FileSummary>("files_restore", { id });
}

export function purgeFile(id: string): Promise<void> {
  return invoke<void>("files_purge", { id });
}

export function duplicateFile(id: string): Promise<FileSummary> {
  return invoke<FileSummary>("files_duplicate", { id });
}

export function setFileFavorite(id: string, isFavorite: boolean): Promise<FileSummary> {
  return invoke<FileSummary>("files_set_flags", { input: { id, isFavorite } });
}

export function setFilePinned(id: string, isPinned: boolean): Promise<FileSummary> {
  return invoke<FileSummary>("files_set_flags", { input: { id, isPinned } });
}

export function setFileTags(fileId: string, tagIds: string[]): Promise<FileSummary> {
  return invoke<FileSummary>("files_set_tags", { input: { fileId, tagIds } });
}

export function moveFile(id: string, folderId: string | null): Promise<FileSummary> {
  return invoke<FileSummary>("files_move", { input: { id, folderId } });
}

export function importFiles(input: ImportFilesInput): Promise<ImportFilesResult> {
  return invoke<ImportFilesResult>("files_import", { input });
}

export function importDirectory(input: ImportDirectoryInput): Promise<ImportFilesResult> {
  return invoke<ImportFilesResult>("files_import_directory", { input });
}

export function searchFiles(query: string): Promise<FileSearchResult> {
  return invoke<FileSearchResult>("files_search", { query });
}

export function exportFile(id: string, destinationPath: string): Promise<FileExportResult> {
  return invoke<FileExportResult>("files_export", { input: { id, destinationPath } });
}

export function exportFiles(ids: string[], destinationDir: string): Promise<FileExportResult> {
  return invoke<FileExportResult>("files_export_many", { input: { ids, destinationDir } });
}

export function refreshFileReferences(): Promise<number> {
  return invoke<number>("files_refresh_references");
}

export function openFile(id: string): Promise<void> {
  return invoke<void>("files_open", { id });
}

export function revealFile(id: string): Promise<void> {
  return invoke<void>("files_reveal", { id });
}

export function previewFile(id: string): Promise<FilePreview> {
  return invoke<FilePreview>("files_preview", { id });
}

export function linkFileNote(fileId: string, noteId: string): Promise<void> {
  return invoke<void>("files_link_note", { input: { fileId, noteId } });
}

export function unlinkFileNote(fileId: string, noteId: string): Promise<void> {
  return invoke<void>("files_unlink_note", { input: { fileId, noteId } });
}

export function linkFileTask(fileId: string, taskId: string): Promise<void> {
  return invoke<void>("files_link_task", { input: { fileId, taskId } });
}

export function unlinkFileTask(fileId: string, taskId: string): Promise<void> {
  return invoke<void>("files_unlink_task", { input: { fileId, taskId } });
}

export function linkFileScript(fileId: string, scriptId: string): Promise<void> {
  return invoke<void>("files_link_script", { input: { fileId, scriptId } });
}

export function unlinkFileScript(fileId: string, scriptId: string): Promise<void> {
  return invoke<void>("files_unlink_script", { input: { fileId, scriptId } });
}

export function dashboardFileStats(): Promise<DashboardFileStats> {
  return invoke<DashboardFileStats>("dashboard_file_stats");
}