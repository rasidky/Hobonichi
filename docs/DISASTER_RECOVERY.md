---
tags: [hobonichi, disaster-recovery]
---

# Disaster recovery

## Simulation (automated)

Rust integration test `full_backup_restore_roundtrip` in `features/backup/service.rs`:

1. Create a temporary workspace and open SQLite.
2. Create a full backup archive.
3. Verify manifest hashes.
4. Restore into a **new** workspace directory (staging + activate).
5. Assert `PRAGMA integrity_check` and restored note file on disk.

Run on Windows:

```bash
cd src-tauri
cargo test full_backup_restore_roundtrip -- --nocapture
```

This does **not** delete your real `%APPDATA%\Hobonichi\workspace`.

## Manual DR checklist

1. Populate a test workspace (notes, tasks, SQL script, attachment).
2. **Backup now** to an external folder; **Verify**.
3. Copy the ZIP to another path (simulates new machine).
4. Queue **Restore** and restart the app.
5. Confirm modules load and file hashes match expectations.

## Corrupt database

If startup fails, use a backup from `.hobonichi/backups/` or `/recovery` to locate archives. Do not delete the damaged `.hobonichi/hobonichi.db` until a verified restore succeeds.

## Untested in CI here

Frontend dialog flows, cancel mid-backup on Windows, and removable-drive edge cases require manual verification on Windows 11.
