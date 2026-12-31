---
tags: [hobonichi, adr]
---

# Architecture decisions

Format: short ADRs for Obsidian. Newest first.

## ADR-016 — Encrypted and incremental backups (9C)

**Status:** Accepted (2026-12-31)

**Context:** Phase 9C adds optional encryption, incremental chains, and selective restore without cloud sync or OS keychains.

**Decision:** Build the same v1 ZIP manifest, then optionally replace the archive bytes with an `MHBKENC1` AES-256-GCM blob keyed by Argon2id from a user passphrase (min 8 chars). Incremental archives record `parent_backup_id` / `chain_root_id`; only changed managed files are packed, but database and meta are always included. Restore accepts `RestoreScope` to replace subtrees. Encrypted archives keep manifest in the existing sidecar for retention listing.

**Consequences:** Passphrase loss means data loss; verification/decrypt uses temp files. Incremental restore requires parent archives on disk.

## ADR-015 — Workspace backup archive v1

**Status:** Accepted (2026-12-30)

**Context:** Phase 9 requires portable, verifiable full workspace backups without copying a live WAL database file.

**Decision:** ZIP container with `manifest.json` (SHA-256 per member), SQLite snapshot via **Online Backup API**, managed directories under `files/`. Sidecar `.zip.meta.json` for discovery independent of SQLite history. Restore stages offline and applies via `pending-restore.json` on next launch so the active DB connection is never overwritten mid-session.

**Consequences:** Restart required after restore. Incremental/encrypted options added in Phase 9C (see ADR-016).

## ADR-014 — Federated FTS for global search

**Status:** Accepted (2026-12-30)

**Context:** Phase 8 needs one search UI across notes, tasks, SQL, files, journal, and calendar without re-indexing all body text into a new table or calling external search APIs.

**Decision:** Keep module-owned FTS5 tables. Add `tasks_fts`, `calendar_events_fts`, and `projects_fts` in migration `008_search`. `global_search` runs bounded FTS queries per module, merges hits in Rust with BM25-based scores plus title/recency boosts, and relies on `build_fts_query` for safe prefix terms. Incremental upserts on CRUD; full rebuild via `global_search_reindex` and drift checks on bootstrap.

**Consequences:** Ranking is deterministic but not a single SQL `UNION`. Phase 8B added query-parser filters, saved searches, optional file-body FTS on reindex, and a command palette; routine search still uses metadata-first paths unless a full reindex with content indexing is run.

---

## ADR-013 — Managed vs referenced file storage

**Status:** Accepted (2026-12-29)

**Context:** Phase 6 must archive documents portably (workspace moves with the user) while still allowing links to large or shared files on disk.

**Decision:** Each `files` row has `storage_mode`: **managed** copies bytes into `workspace/attachments/<uuid>.<ext>` with atomic copy; **referenced** stores only the user-chosen absolute path and `ref_status` when missing. Import never deletes the source file. Trashing/purging a referenced row removes metadata only, not the external file. Managed purge deletes the vault copy only.

**Consequences:** Duplicates are detected by SHA-256 on import; referenced rows need `files_refresh_references` on boot. Open/reveal uses validated absolute paths and the opener plugin — no execution of macros or scripts inside the app.

---

## ADR-012 — Native file pickers through `tauri-plugin-dialog`

**Status:** Accepted (2026-12-29)

**Context:** Phase 3 must import/export `.md` files without giving the frontend broad filesystem access.

**Decision:** Use the official dialog plugin (`open` / `save` from `@tauri-apps/plugin-dialog`, permissions `dialog:allow-open` and `dialog:allow-save`). Only the picked absolute paths are passed to Rust; no general fs plugin permission is granted. Import reads those files and writes copies into `notes/`; export writes only to the picked path/folder.

**Consequences:** OS-native dialogs; the rest of the filesystem stays unreachable from JavaScript. The import/export commands trust the picked path only as a source (import) or destination (export); note file names themselves stay validated and workspace-relative.

---

## ADR-011 — Excerpt column stored in SQLite

**Status:** Accepted (2026-12-29)

**Context:** Note lists need a short preview. Reading and parsing every `.md` file on each list load is slow and unnecessary.

**Decision:** Add `notes.excerpt` (migration `003_notes`), a plain-text preview of ≤160 chars computed on create/save/external resync (`service::make_excerpt` strips Markdown syntax). Lists read only SQLite.

**Consequences:** Fast lists from DB alone; the excerpt can lag if a file is edited outside the app until the note is opened again (which resyncs it).

---

## ADR-010 — CodeMirror 6 editor, `markdown-it` + DOMPurify preview

**Status:** Accepted (2026-12-29)

**Context:** The Markdown editor needs highlighting, undo/redo and embedded code-block highlighting without building an editor from scratch.

**Decision:** CodeMirror 6 assembled from `@codemirror/*` packages (state/view/commands/language + markdown, sql, rust, python, javascript, json language packages, `StreamLanguage` bash from `@codemirror/legacy-modes`). Editor theme and a `HighlightStyle` that maps Lezer tags to CSS classes, so colors follow the light/dark CSS variables. Preview uses `markdown-it` rendered into `v-html` and passed through **DOMPurify** (forbids `style`, forms, iframes, event handlers; links get `target="_blank" rel="noopener noreferrer nofollow"`).

**Consequences:** Tree-shakeable, MIT-licensed, local-only. Bundle grows (~1 MB minified JS, 370 kB gzipped) — acceptable for a desktop app; can be code-split later.

---

## ADR-009 — External-change detection with a content hash

**Status:** Accepted (2026-12-29)

**Context:** Notes are plain files; another tool may edit them while the app is open.

**Decision:** `notes.content_hash` = SHA-256 hex of the LF-normalized body. Every save sends `base_hash`; Rust compares it with `content_hash` and the current disk hash and returns `external_change` on mismatch unless `force: true`. Opening a note whose disk hash differs from `content_hash` adopts the disk content, resyncs metadata/excerpt/FTS and reports `externalChange: true`. The UI shows a conflict banner with **Load disk version** and **Overwrite with my edits**.

**Consequences:** No silent overwrites; the user always makes the final call. Disk is the source of truth for body text; DB tracks what the app last wrote.

---

## ADR-008 — FTS5 index kept in sync by Rust, rebuilt at startup if it drifts

**Status:** Accepted (2026-12-29)

**Context:** `notes_fts` (from `002_core_schema`) must match note content but SQLite triggers would duplicate the transaction logic in Rust.

**Decision:** No triggers. `service` upserts/deletes FTS rows inside the same transaction as note writes/creates/purges. At startup `sync_index_if_needed` compares row counts and calls `reindex_all` (DB titles + files on disk) if they differ. User search text is converted to quoted prefix terms (`"word"*`, AND-joined) in `repo::build_fts_query`, so FTS operators and SQL metacharacters typed by the user are never interpreted.

**Consequences:** Search is always parameterized and injection-safe; a corrupted or missing index self-heals on the next launch.

---

## ADR-007 — Markdown bodies on disk, atomic writes, workspace-relative file names

**Status:** Accepted (2026-12-29)

**Context:** The notes feature stores Markdown; the user must be able to read/edit the files directly, and a crash must not corrupt them.

**Decision:** One file per note: `notes/<uuid>.md`. SQLite `notes.file_path` stores only the file name; `fs::resolve_note_path` validates it (`[A-Za-z0-9._-]`, `.md` suffix, no `..`, separators or drive prefixes) and joins it with the workspace `notes/` directory. Writes go to `<uuid>.md.tmp` in the same directory, `sync_all`, then rename (`write_atomic`). UTF-8 only, 5 MB limit, CRLF normalized to LF. Title fallback `Untitled`; excerpt computed from the body.

**Consequences:** Workspace can never be escaped through a note path; note contents survive crashes; files are portable and human-readable. Empty/odd disk edits are caught by the hash comparison (ADR-009).

---

## ADR-006 — Lightweight in-house UI kit (`Hi*`)

**Status:** Accepted (2026-12-29)

**Context:** Phase 2 needs consistent components without heavy UI frameworks.

**Decision:** Small Vue SFCs in `src/shared/ui/` with Tailwind only. Icons via `@lucide/vue`. No Headless UI / Radix / shadcn port.

**Consequences:** Full control and small bundle; we own accessibility improvements incrementally.

---

## ADR-005 — `tauri-plugin-window-state` for geometry

**Status:** Accepted (2026-12-29)

**Decision:** Persist window size/position with official window-state plugin; restore in `main.ts` when `__TAURI_INTERNALS__` is present.

**Consequences:** Dev and release builds behave the same; browser-only `npm run dev` skips restore.

---

## ADR-004 — Phase 1 schema in DB, logic later

**Status:** Accepted (2026-12-29)

**Context:** We need a stable schema early without building UI.

**Decision:** Apply migration `002_core_schema` with all entity tables empty. No Rust repositories or Vue screens for those entities until Phase 2+.

**Consequences:** Dashboard can list tables via IPC; no user-facing data entry yet.

---

## ADR-003 — Default workspace under AppData

**Status:** Accepted (2026-12-29)

**Context:** Phase 1 has no workspace picker UI.

**Decision:** Default root = `%APPDATA%\Hobonichi\workspace`. User-chosen path comes later via `workspace_settings` or dedicated command.

**Consequences:** Predictable path on Windows; easy to document for backup.

---

## ADR-002 — rusqlite bundled SQLite

**Status:** Accepted (2026-12-29)

**Decision:** Use `rusqlite` with feature `bundled` so builds do not depend on a system SQLite install on Windows.

**Consequences:** Slightly larger binary; consistent SQLite version across machines.

---

## ADR-001 — Single `Mutex<Connection>` (no pool yet)

**Status:** Accepted (2026-12-29)

**Decision:** One shared connection behind `Mutex` for Phase 1. Introduce `r2d2` only if profiling shows lock contention.

**Consequences:** Simple mental model; sufficient for a single-user desktop app.