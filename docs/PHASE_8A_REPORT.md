---
tags: [hobonichi, phase-report]
---

# Phase 8A report — Global search & unified indexing

**Date:** 2026-12-30  
**App version:** 0.7.0  
**Status:** Ready for verification on Windows; awaiting approval before Phase 8B.

## Delivered

### Backend

- Migration `008_search.sql`: `tasks_fts`, `calendar_events_fts`, `projects_fts`, `search_index_state`.
- `features/search`: federated FTS queries, merge/rank, filter parsing, index sync/rebuild.
- IPC: `global_search`, `global_search_reindex`, `global_search_index_status`.
- Bootstrap calls `sync_derived_indices` (notes/sql/files/journal rebuild paths + task/event/project FTS drift repair).
- Incremental FTS upsert/delete on task, calendar event, and project CRUD.

### Frontend

- `GlobalSearchDialog` via `Ctrl+K` / `uiStore`: debounce, entity type filters, include archived/trash, keyboard navigation, snippet highlights.
- `openSearchHit` navigates with route query; workspaces open the target (`note`, `script`, `file`, `date`, `task`, `project`, `event` → calendar day).

### Docs

- `CHANGELOG`, `ROADMAP`, `DATABASE`, `ARCHITECTURE`, `DECISIONS` (ADR-014), `CLAUDE.md` updated.

## Verification (run on your machine)

```bash
npm install
node ./node_modules/vue-tsc/bin/vue-tsc.js --noEmit
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

Manual checklist:

1. `Ctrl+K` → search a term present in a note title/body; Enter opens the note.
2. Repeat for task, SQL script, file display name, journal entry, calendar event title, project name.
3. Toggle archived/trash filters; confirm trashed tasks disappear unless trash is included.
4. After editing a task title, search finds the new text without restarting the app.
5. Settings/foundation and `Ctrl+1…7` navigation still work.

**Automated in sandbox:** `vue-tsc --noEmit` passed; `cargo test` not run here (no Rust toolchain in agent VM).

## Known limits (by design for 8A)

- No command palette or quick actions (8B).
- Query grammar partial: `type:`, `tag:`, `project:`, `is:favorite`, `is:archived` only — no `after:`/`before:`/`ext:`/`dialect:` yet.
- Task tag filter in global search not wired in SQL (project filter works for tasks).
- Calendar event deep link jumps to the event's start date; editor does not open in edit mode for existing events.
- File search uses metadata FTS, not full document text extraction.
- No semantic/vector search, cloud indexing, or external APIs.

## Approval

Phase 8B should not start until you explicitly approve after verifying 8A on Windows.