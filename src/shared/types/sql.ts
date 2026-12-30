/** Mirrors Rust `features::sql::models` (serde camelCase). */

import type { Tag } from "@/shared/types/notes";

export type SqlDialect = "oracle" | "mysql" | "postgres" | "sqlite" | "mssql" | "generic";

export interface SqlFolder {
  id: string;
  name: string;
  parentId: string | null;
  sortOrder: number;
}

export interface ScriptSummary {
  id: string;
  title: string;
  dialect: string;
  dbVersion: string | null;
  folderId: string | null;
  isFavorite: boolean;
  createdAt: string;
  updatedAt: string;
  deletedAt: string | null;
  archivedAt: string | null;
  description: string;
  tags: Tag[];
}

export interface LinkedNoteSummary {
  id: string;
  title: string;
}

export interface LinkedTaskSummary {
  id: string;
  title: string;
  status: string;
}

export interface ScriptDetail {
  script: ScriptSummary;
  body: string;
  contentHash: string;
  externalChange: boolean;
  linkedNotes: LinkedNoteSummary[];
  linkedTasks: LinkedTaskSummary[];
}

export interface ListScriptsInput {
  trash?: boolean;
  archived?: boolean;
  favorites?: boolean;
  folderId?: string;
  unfiled?: boolean;
  dialect?: string;
  tagId?: string;
  query?: string;
}

export interface CreateScriptInput {
  title?: string;
  body?: string;
  description?: string;
  dialect?: string;
  dbVersion?: string;
  folderId?: string;
  tagIds?: string[];
}

export interface SaveScriptInput {
  id: string;
  title: string;
  body: string;
  description: string;
  dialect: string;
  dbVersion?: string | null;
  baseHash: string;
  force?: boolean;
}

export interface MoveScriptInput {
  id: string;
  folderId: string | null;
}

export interface ScriptFlagsInput {
  id: string;
  isFavorite: boolean;
}

export interface CreateSqlFolderInput {
  name: string;
  parentId?: string | null;
}

export interface RenameSqlFolderInput {
  id: string;
  name: string;
}

export interface SetScriptTagsInput {
  scriptId: string;
  tagIds: string[];
}

export interface SqlSearchHit {
  scriptId: string;
  title: string;
  snippet: string;
}

export interface SqlSearchResult {
  hits: SqlSearchHit[];
  query: string;
}

export interface FileFailure {
  path: string;
  message: string;
}

export interface SqlImportResult {
  imported: ScriptSummary[];
  failed: FileFailure[];
}

export interface SqlExportResult {
  exported: number;
  files: string[];
  failed: FileFailure[];
}

export interface ScriptVersionSummary {
  id: string;
  scriptId: string;
  title: string;
  dialect: string;
  contentHash: string;
  createdAt: string;
}

export interface ScriptVersionDetail {
  id: string;
  scriptId: string;
  title: string;
  description: string;
  dialect: string;
  dbVersion: string | null;
  body: string;
  contentHash: string;
  createdAt: string;
}

export interface SqlTemplate {
  id: string;
  name: string;
  description: string;
  bodyTemplate: string;
  dialect: string;
  dbVersion: string | null;
  isSystem: boolean;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface SqlArchiveDailyReport {
  id: string;
  archiveDate: string;
  scriptCount: number;
  createdAt: string;
}

export interface ArchiveDailyScriptsResult {
  report: SqlArchiveDailyReport;
  archivedScriptIds: string[];
}

export interface DialectCount {
  dialect: string;
  count: number;
}

export interface DashboardSqlStats {
  totalActive: number;
  favorites: number;
  archived: number;
  recent: ScriptSummary[];
  dialectCounts: DialectCount[];
}

export const SQL_DIALECT_OPTIONS: { value: SqlDialect; label: string }[] = [
  { value: "oracle", label: "Oracle / PL-SQL" },
  { value: "mysql", label: "MySQL" },
  { value: "postgres", label: "PostgreSQL" },
  { value: "sqlite", label: "SQLite" },
  { value: "mssql", label: "SQL Server" },
  { value: "generic", label: "Generic SQL" },
];