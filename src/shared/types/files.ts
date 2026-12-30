/** Mirrors Rust `features::files::models` (serde camelCase). */

import type { Tag } from "@/shared/types/notes";

export type StorageMode = "managed" | "referenced";
export type DuplicatePolicy = "skip" | "keep_both" | "link";

export interface FileFolder {
  id: string;
  name: string;
  parentId: string | null;
  sortOrder: number;
}

export interface FileSummary {
  id: string;
  displayName: string;
  originalFilename: string;
  fileExtension: string;
  mimeType: string | null;
  sizeBytes: number | null;
  storageMode: StorageMode;
  folderId: string | null;
  projectId: string | null;
  isFavorite: boolean;
  isPinned: boolean;
  createdAt: string;
  updatedAt: string;
  importedAt: string | null;
  archiveDate: string | null;
  reportingDate: string | null;
  description: string;
  refStatus: string | null;
  contentHash: string;
  tags: Tag[];
}

export interface FileLinkedNote {
  id: string;
  title: string;
}

export interface FileLinkedTask {
  id: string;
  title: string;
  status: string;
}

export interface FileLinkedScript {
  id: string;
  title: string;
  dialect: string;
}

export interface FileDetail {
  file: FileSummary;
  absolutePath: string;
  linkedNotes?: FileLinkedNote[];
  linkedTasks?: FileLinkedTask[];
  linkedScripts?: FileLinkedScript[];
}

export interface FilePreview {
  kind: string;
  mimeType: string | null;
  text: string | null;
  dataBase64: string | null;
  tooLarge: boolean;
}

export interface ExtensionCount {
  extension: string;
  count: number;
}

export interface DashboardFileStats {
  totalActive: number;
  favorites: number;
  trashCount: number;
  brokenRefs: number;
  managedBytesTotal: number;
  attachmentsDirBytes: number;
  recent: FileSummary[];
  extensionCounts: ExtensionCount[];
}

export interface ListFilesInput {
  trash?: boolean;
  favorites?: boolean;
  pinned?: boolean;
  folderId?: string;
  unfiled?: boolean;
  tagId?: string;
  projectId?: string;
  extension?: string;
  archiveDate?: string;
  archiveFrom?: string;
  archiveTo?: string;
  storageMode?: StorageMode;
}

export interface ImportFilesInput {
  paths: string[];
  storageMode?: StorageMode;
  folderId?: string;
  projectId?: string;
  archiveDate?: string;
  reportingDate?: string;
  onDuplicate?: DuplicatePolicy;
  linkAsNote?: boolean;
  linkAsSql?: boolean;
}

export interface ImportDirectoryInput {
  directory: string;
  storageMode?: StorageMode;
  folderId?: string;
  projectId?: string;
  archiveDate?: string;
  reportingDate?: string;
  onDuplicate?: DuplicatePolicy;
}

export interface UpdateFileInput {
  id: string;
  displayName?: string;
  description?: string;
  folderId?: string | null;
  projectId?: string | null;
  archiveDate?: string | null;
  reportingDate?: string | null;
}

export interface ImportItemResult {
  file: FileSummary | null;
  skipped: boolean;
  linkedExistingId: string | null;
  path: string;
  message: string | null;
}

export interface ImportFilesResult {
  items: ImportItemResult[];
  failed: { path: string; message: string }[];
}

export interface FileSearchHit {
  fileId: string;
  title: string;
  snippet: string;
}

export interface FileSearchResult {
  hits: FileSearchHit[];
  query: string;
}

export interface FileExportResult {
  exported: number;
  files: string[];
  failed: { path: string; message: string }[];
}