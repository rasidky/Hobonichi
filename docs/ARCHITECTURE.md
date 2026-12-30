---
tags: [hobonichi, architecture]
---

# Architecture

Hobonichi is an offline-first personal productivity desktop app. Covers **Phase 1–2 (foundation + shell)**, **Phase 3 (notes)**, **Phase 4A (tasks)**, **Phase 5A (SQL scripts)**, and **Phase 6A (file library metadata)**.

## Layers

| Layer | Location | Responsibility |
|-------|----------|----------------|
| Presentation | `src/` (Vue 3) | Shell layout, feature views, Pinia, IPC wrappers |
| UI kit | `src/shared/ui/` | Stateless `Hi*` components |
| IPC boundary | `src-tauri/src/ipc/` | Thin `#[tauri::command]` handlers → `Result<T, CommandError>` |
| Application | `src-tauri/src/workspace/` | Bootstrap workspace on disk, wire DB, sync FTS index |
| Domain | `src-tauri/src/features/notes/` | `models` (DTOs), `fs` (atomic file IO), `repo` (SQL/FTS), `service` (rules) |
| Data access | `src-tauri/src/db/` | SQLite connection, migration runner |
| Core | `src-tauri/src/core/` | Paths, shared errors (`AppError` → `CommandError`) |

```mermaid
flowchart TB
  subgraph vue [Vue Frontend]
    Shell[AppLayout + stores]
    NotesUI[notes workspace / editor]
    UI[shared/ui]
    NotesStore[Pinia notesStore]
  end
  subgraph tauri [Tauri Rust]
    IPC[ipc/system.rs + ipc/notes.rs]
    SVC[features/notes/service]
    REPO[features/notes/repo]
    FS[features/notes/fs]
    WS[workspace/bootstrap]
    DB[db/connection]
    SQL[(SQLite + FTS5)]
    DISK[(notes/*.md)]
  end
  Shell --> NotesUI
  NotesUI --> UI
  NotesUI --> NotesStore
  NotesStore -->|invoke| IPC
  IPC --> WS
  WS --> DB
  WS --> SVC
  IPC --> SVC
  SVC --> REPO
  SVC --> FS
  REPO --> DB
  DB --> SQL
  FS --> DISK
```

## Frontend structure

| Path | Role |
|------|------|
| `src/app/layouts/AppLayout.vue` | Shell grid: sidebar, top bar, main, status bar |
| `src/app/components/` | `AppSidebar`, `AppTopBar`, `GlobalSearchDialog`, error banner |
| `src/app/stores/theme.ts` | `light` / `dark` / `system` → `html.dark` |
| `src/app/stores/ui.ts` | Sidebar collapse, search modal, global loading counter |
| `src/app/stores/error.ts` | Single error banner for failed IPC / async work |
| `src/shared/config/navigation.ts` | Route metadata + Lucide icons + shortcut indices |
| `src/shared/composables/` | `useKeyboardShortcuts`, `useFoundationStatus` |
| `src/shared/types/notes.ts` | TypeScript mirrors of Rust DTOs (camelCase) |
| `src/features/dashboard/views/` | Dashboard (mock data) |
| `src/features/notes/views/NotesWorkspaceView.vue` | Three-panel notes workspace + dialogs + context menus |
| `src/features/notes/components/` | `NotesSidebar`, `FolderTree`, `NotesList`, `EditorPane`, `MarkdownEditor`, `MarkdownPreview`, `NameDialog`, `ConfirmDialog`, `ContextMenu` |
| `src/features/notes/stores/notesStore.ts` | Pinia setup store: lists, filters, selection, draft, debounced save, conflicts |
| `src/features/notes/api/notesApi.ts` | Typed `invoke()` wrappers (one per command) |
| `src/features/notes/utils/` | `markdown.ts` (render + word/char count, snippet parse), `errors.ts` |
| `src/features/notes/composables/usePanelWidth.ts` | Draggable / resizable panel widths |
| `src/features/settings/views/SettingsView.vue` | Settings + foundation status |

**Data flow (errors):** `invoke()` failure → `useErrorStore.report()` → `AppErrorBanner`. Rust returns `CommandError { code, message }`; `code` is one of `database_error`, `io_error`, `validation_error`, `not_found`, `conflict`, `external_change`, `forbidden`, `app_error`.

**Data flow (loading):** long operations call `useUiStore().beginLoading()` / `endLoading()` → overlay in `AppLayout`.

## Notes workspace (Phase 3)

### Panels

`NotesWorkspaceView` = navigation sidebar (`NotesSidebar` + recursive `FolderTree`) · note list (`NotesList`, search box, import/export buttons) · editor (`EditorPane`). Panel widths are persisted in `localStorage` (`hobonichi.notes.width.sidebar`, `hobonichi.notes.width.list`, `hobonichi.notes.layout`). Editor mode (`hobonichi.notes.mode`), the editor language selector (`hobonichi.notes.language`) and sidebar visibility (`hobonichi.notes.sidebar.visible`) are also persisted.

Below 1024 px the list and editor swap; the editor shows a Back button instead of the side-by-side layout.

### Library views

`All notes`, `Favorites`, `Trash`, `No folder` (unfiled), any folder (includes descendants), any tag. Pinned notes sort first (`is_pinned DESC, updated_at DESC`).

### Editor

- CodeMirror 6 (`MarkdownEditor.vue`): Markdown highlighting with embedded fenced code blocks for SQL, Rust, Python, JavaScript/TypeScript, JSON and Bash. Themes follow `themeStore.isDark` via CSS classes (`.cm-h-*`).
- `Edit` · `Split` · `Preview`. Split view scroll-syncs the preview. Preview renders with `markdown-it` and is sanitized by DOMPurify (`MarkdownPreview.vue`: forbids `style`, forms, iframes, event handlers; links open with `rel="noopener noreferrer nofollow"` and `target="_blank"`).
- Undo/redo (`history`), `Ctrl+S` save, word/character count, `Untitled` fallback for an empty title.
- Trash view is a read-only Markdown preview.

### Auto-save and consistency

1. Edits update the Pinia draft; `scheduleSave()` debounces ~1 s (`AUTOSAVE_DELAY_MS`).
2. `saveNow(force)` calls `notes_save` with `baseHash` (the hash of the last known disk content).
3. Rust `service::save_note`:
   - reads the current file on disk and compares its SHA-256 (normalized LF) with `base_hash`;
   - mismatch → `Err(ExternalChange)` unless `force=true`;
   - otherwise write atomically (`<uuid>.md.tmp` → `sync_all` → rename), update `content_hash`, `excerpt`, `updated_at`, and re-upsert the FTS row in one transaction.
4. Frontend save states: `idle | saved | dirty | saving | error | conflict`. On `external_change` the editor shows a conflict banner: **Load disk version** (`notes_get`) or **Overwrite with my edits** (`notes_save` with `force: true`).
5. On open (`notes_get`) a disk hash that differs from `content_hash` is treated as an external edit: the disk content is adopted, metadata + excerpt + FTS are resynced, and `externalChange: true` is returned so the UI can notify. A missing file is `not_found`.

Saves are chained (an in-flight save promise is awaited before the next one starts) and flushed on selection change, route leave, unmount, and the window `beforeunload` event.

### Search

FTS5 virtual table `notes_fts(note_id UNINDEXED, title, body)` (`porter unicode61`). The user's text is tokenized into quoted prefix terms (`"word"*`, AND-joined) by `repo::build_fts_query` — user input never touches FTS syntax directly. Results use `snippet()` (markers `\u0001`/`\u0002`, parsed into `<mark>` by `parseSnippet`) and are ranked by `bm25()`, limited to 100 hits; trashed notes are excluded unless `include_trash`. The store also lists active notes so hits resolve to full summaries.

### Folders and tags

- Folders: nested via `parent_id`; sibling names are unique per parent. Deleting a folder re-parents its children and moves its notes to the deleted folder's parent.
- Tags: names are unique case-insensitively (leading `#` stripped); colors are validated `#rrggbb` or auto-picked from a palette. `tag_links` is polymorphic (`entity_type = 'note'`).

### Import / export

File pickers come from `@tauri-apps/plugin-dialog` (`open`/`save`). The chosen absolute paths are passed to Rust: `notes_import` copies `.md` files into `notes/` as new UUID notes (title from the first `# H1`, else file stem); `notes_export` writes to a chosen file path; `notes_export_many` writes into a chosen folder with sanitized, unique file names. Failures are collected per file (`ImportResult.failed` / `ExportResult.failed`) instead of aborting the batch.

## Files workspace (Phase 6A)

`FilesWorkspaceView` mirrors the notes/sql three-panel pattern: filter sidebar (all, favorites, archive by `archive_date`, trash, nested `file_categories`) · searchable list/grid · metadata detail (tags, dates, storage mode, broken-reference warning).

- **Import:** dialog or drag-drop passes absolute paths to `files_import` / `files_import_directory`. **Managed** mode copies into `attachments/` (SHA-256, size cap); **referenced** stores the external path. Duplicate policy: skip, keep both, or link to an existing hash match. Source paths are never deleted by the app.
- **Search:** FTS5 on `files_fts`; same quoted-prefix query builder as notes/sql.
- **Lifecycle:** soft trash (`deleted_at`), restore, purge (managed bytes only). Export copies out via dialog-selected paths.
- **OS integration:** `files_open` / `files_reveal` via `tauri-plugin-opener` after path validation (no traversal, symlink checks on import).

Phase 6B adds in-app preview (`files_preview`), cross-module link pickers, and `dashboard_file_stats`.

## Workspace on disk

Default root:

`%APPDATA%\Hobonichi\workspace\`

| Path | Purpose |
|------|---------|
| `.hobonichi/hobonichi.db` | SQLite database (metadata, tags, FTS index) |
| `.hobonichi/backups/` | Manual backups (later) |
| `notes/` | Markdown note bodies: one `<uuid>.md` file per note |
| `attachments/` | File vault binaries |
| `sql/` | Optional `.sql` exports |

Note `file_path` in SQLite is only the file name (`<uuid>.md`); Rust validates it (ASCII `[A-Za-z0-9._-]`, `.md` suffix, no `..`/separators) and resolves it against the workspace `notes/` directory, so no path can escape the workspace.

The **Git repository** holds source code only. User data lives under the workspace path above.

## IPC

| Command | Purpose |
|---------|---------|
| `get_foundation_status` | Workspace path, DB path, migrations, table list |
| `notes_list(input?)` | Notes by view: `{ trash?, favorites?, folderId?, unfiled?, tagId? }` → `NoteSummary[]` |
| `notes_get(id)` | `NoteDetail` (summary + body + `contentHash` + `externalChange`) |
| `notes_create(input)` | `{ title?, body?, folderId?, tagIds? }` → `NoteDetail` |
| `notes_save(input)` | `{ id, title, body, baseHash, force? }` → `NoteDetail` (optimistic concurrency) |
| `notes_set_flags(input)` | `{ id, isPinned, isFavorite }` |
| `notes_move(input)` | `{ id, folderId? }` |
| `notes_trash(id)` / `notes_restore(id)` / `notes_purge(id)` | Soft delete, restore, permanent delete |
| `notes_empty_trash()` | Purge everything in trash → count |
| `notes_duplicate(id)` | Copy `"{title} (copy)"` with tags |
| `notes_set_tags(input)` | `{ noteId, tagIds }` |
| `notes_search(query, includeTrash?)` | FTS5 search → `SearchResult { hits, query }` |
| `notes_import(files)` | Import Markdown files by absolute path → `ImportResult` |
| `notes_export(input)` | `{ id, destinationPath }` → `ExportResult` |
| `notes_export_many(input)` | `{ ids, destinationDir }` → `ExportResult` |
| `folders_list()` / `folders_create(input)` / `folders_rename(input)` / `folders_delete(id)` | Folder tree CRUD |
| `tags_list()` / `tags_create(input)` / `tags_delete(id)` | Tag CRUD |

All note DTOs and inputs use `#[serde(rename_all = "camelCase")]`; frontend calls use the same camelCase keys.

## Global search (Phase 8A)

| Piece | Role |
|-------|------|
| `features/search/service.rs` | Parses light filters (`type:`, `tag:`, `project:`, `is:favorite`, `is:archived`), calls `sync_derived_indices`, merges module FTS queries, applies score boosts (title match + recency). |
| `features/search/repo.rs` | Per-entity FTS SELECT + `merge_rank_hits`; `reindex_*_fts` and incremental `*_fts_upsert` / `*_fts_delete` for tasks, events, projects. |
| `GlobalSearchDialog.vue` | Shell overlay (`uiStore.searchOpen`, `Ctrl+K`); debounced `global_search` IPC. |
| `openSearchHit` | Routes with query params consumed by workspace views (`note`, `script`, `file`, `date`, `task`, `project`, `event`). |

Existing FTS tables (`notes_fts`, `sql_scripts_fts`, `files_fts`, `journal_entries_fts`) stay authoritative for those domains; global search does not duplicate their content into a single mega-index.

| Command | Purpose |
|---------|---------|
| `global_search(input)` | `GlobalSearchResult { hits, query, totalEstimate }` |
| `global_search_reindex()` | Rebuild derived indices + tasks/events/projects FTS |
| `global_search_index_status()` | Counts / last rebuild metadata |

## Window & layout persistence

| Mechanism | Storage |
|-----------|---------|
| Theme, sidebar, notes layout | `localStorage` (frontend) |
| Window size/position | `tauri-plugin-window-state` (plugin-managed files under app data) |

## Tauri plugins in use

`tauri-plugin-opener`, `tauri-plugin-window-state`, `tauri-plugin-dialog` (permissions `dialog:allow-open`, `dialog:allow-save` in `src-tauri/capabilities/default.json`).

## Related

- [[DATABASE]]
- [[DECISIONS]]
- [[ROADMAP]]
