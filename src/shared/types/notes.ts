/** Mirrors Rust `features::notes::models` (serde camelCase). */

export interface Tag {
  id: string;
  name: string;
  color: string | null;
  noteCount: number;
}

export interface Folder {
  id: string;
  name: string;
  parentId: string | null;
  sortOrder: number;
}

export interface NoteSummary {
  id: string;
  title: string;
  filePath: string;
  folderId: string | null;
  isPinned: boolean;
  isFavorite: boolean;
  createdAt: string;
  updatedAt: string;
  deletedAt: string | null;
  excerpt: string;
  tags: Tag[];
}

export interface NoteDetail {
  note: NoteSummary;
  body: string;
  contentHash: string;
  externalChange: boolean;
}

export interface ListNotesInput {
  trash?: boolean;
  favorites?: boolean;
  folderId?: string;
  unfiled?: boolean;
  tagId?: string;
}

export interface CreateNoteInput {
  title?: string;
  body?: string;
  folderId?: string | null;
  tagIds?: string[];
}

export interface SaveNoteInput {
  id: string;
  title: string;
  body: string;
  baseHash?: string | null;
  force?: boolean;
}

export interface NoteFlagsInput {
  id: string;
  isPinned?: boolean;
  isFavorite?: boolean;
}

export interface MoveNoteInput {
  id: string;
  folderId: string | null;
}

export interface CreateFolderInput {
  name: string;
  parentId?: string | null;
}

export interface RenameFolderInput {
  id: string;
  name: string;
}

export interface CreateTagInput {
  name: string;
  color?: string | null;
}

export interface SetNoteTagsInput {
  noteId: string;
  tagIds: string[];
}

export interface SearchHit {
  noteId: string;
  title: string;
  /** FTS5 snippet; matches are wrapped in \u0001 … \u0002. */
  snippet: string;
}

export interface SearchResult {
  hits: SearchHit[];
  query: string;
}

export interface FileFailure {
  path: string;
  message: string;
}

export interface ImportResult {
  imported: NoteSummary[];
  failed: FileFailure[];
}

export interface ExportResult {
  exported: number;
  files: string[];
  failed: FileFailure[];
}

/** Structured error returned by every IPC command (`CommandError` in Rust). */
export interface CommandError {
  code: string;
  message: string;
}
