---
tags: [hobonichi, backup]
---

# Backup and restore (Phase 9A + 9B + 9C)

## Scope

Full workspace backups include:

- SQLite database (consistent snapshot via SQLite Online Backup API)
- Markdown notes (`notes/`)
- SQL scripts (`sql/`)
- Journal bodies (`journal/`)
- Managed attachments (`attachments/`)
- Exported `workspace_settings` rows and optional UI preferences JSON from localStorage

Excluded by default:

- Nested `MyHobonichi-backup-*.zip` files inside managed folders
- Staging directories (`.hobonichi/backup-staging`, `restore-staging`)
- Rebuildable search FTS may be reindexed after restore

## Archive format (v1)

Portable **ZIP** with:

| Entry | Purpose |
|-------|--------|
| `manifest.json` | Format version, IDs, schema versions, SHA-256 per member |
| `database/hobonichi.db` | Consistent DB snapshot |
| `meta/workspace_settings.json` | Settings export |
| `meta/ui_preferences.json` | Optional device UI prefs |
| `files/{notes,sql,journal,attachments}/…` | Managed workspace files |

Sidecar: `MyHobonichi-backup-{uuid}.zip.meta.json` beside the archive for discovery without opening the zip.

Filename pattern: `MyHobonichi-backup-{uuid}.zip`

## Manual backup

Settings → **Backup & recovery** → **Backup now** (choose destination folder).

Optional **Backup options**:

| Option | Behavior |
|--------|----------|
| **Full** | All managed files + DB snapshot (default). |
| **Incremental** | Parent archive required; includes changed files (by SHA-256 vs parent manifest) plus always `database/` and `meta/`. |
| **Encryption password** | Min 8 characters; replaces ZIP payload with encrypted blob (`MHBKENC1`). Password is **not** stored in the app — required to verify or restore. |

Progress events: `backup://progress` (stage, byte/file counts). Cancel via **Cancel** (`backup_cancel`).

## Verification

After creation the archive is verified (manifest + per-file SHA-256). History rows store `verification_status: passed`. Re-verify from the history table.

## Restore

1. Verify archive (password prompt when encrypted).
2. **Restore** → preview warnings, incremental chain length, and required disk space. Adjust **Restore scope** checkboxes for partial restore (e.g. notes only).
3. Confirm — creates a **pre-restore safety backup** under `.hobonichi/backups/`, stages extracted files, writes `.hobonichi/pending-restore.json`.
4. **Restart MyHobonichi** — startup applies the staged workspace before opening the database.

Previous data is moved to `.hobonichi/pre-restore-{timestamp}/`.

## Pre-migration safety backup

Before applying new schema migrations on an existing workspace, MyHobonichi writes a verified archive to `.hobonichi/backups/pre-migration/`.

## Recovery UI

Route `/recovery` — workspace health probe and folder scan for archives (no dependency on `backup_history`).

## Automation (Phase 9B)

Settings → **Backup automation**:

| Area | Behavior |
|------|----------|
| **Destinations** | One or more external folders; scheduled runs write to every **enabled** destination (in `sort_order`). |
| **Schedule** | Frequencies: `daily`, `weekdays`, `weekly`, `monthly`, `interval_hours`. Optional **Run on exit** and **Run missed on startup**. |
| **Polling** | While the app runs, the shell calls `backup_poll_scheduler` on mount and every 5 minutes (not a background OS scheduler). |
| **Retention** | Preview then **Apply** — keeps recent/daily/weekly/monthly buckets, respects **pinned** archives, optional `max_total_bytes`. Never deletes the only remaining **verified** backup. |
| **Integrity** | One-shot report: DB `integrity_check`, expected dirs, managed file rows vs disk, destination path reachability. |
| **Portability** | Override workspace root via `workspace-root.txt` under app data (`%APPDATA%/Hobonichi/`). Change takes effect after restart. |

Notifications on scheduled success/failure use `tauri-plugin-notification` when enabled in schedule settings.

## Incremental chains (Phase 9C)

Each incremental archive references `parent_backup_id` in `manifest.json`. Restore walks the chain (oldest → newest) into one staging directory before apply. Missing parent archives produce warnings in the restore preview.

## Encryption (Phase 9C)

Encrypted files are not standard ZIPs at rest; verification decrypts to a temporary plain ZIP to check SHA-256 members. The sidecar `*.zip.meta.json` still holds the manifest for retention and history without opening the blob.

## Limitations

**Out of scope:** cloud sync/upload; OS credential stores; backing up backup ZIPs nested in managed attachment trees.