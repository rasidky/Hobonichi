# Phase 5B report — SQL polish

**Version:** 0.9.0  
**Date:** 2026-12-30

## Delivered

- SQLite migration `010_sql_polish.sql`.
- Version snapshots on save (title, description, dialect, `db_version`, body); list, diff vs current, restore.
- SQL templates with starter pack; create script from template; `{{date}}` replaced from client local date.
- Daily archive: scripts with `updated_at` on client local calendar day get `archived_at`; sidebar archive mode and unarchive.
- Junction tables `sql_script_notes`, `sql_script_tasks`; link/unlink in SQL workspace.
- IPC `dashboard_sql_stats`; dashboard SQL card (active/favorites/archived counts, recent scripts, dialect counts).

## Verify

```bash
npm install
npm run build
cd src-tauri && cargo test && cd ..
npm run tauri dev
```

Manual:

1. Open SQL workspace — edit a script twice; open History — see versions and diff; restore an older version.
2. Templates — create from starter; save a user template; new script from template with today’s date in body.
3. Archive — update a script today; run “Archive today’s scripts”; switch to Archive mode; unarchive one script.
4. Links — attach a note and a task; open links from the panel.
5. Dashboard — SQL section shows counts and recent scripts (not mock data).

## Next

Confirm on Windows, then approve Phase 6B, 7B, or 8B.