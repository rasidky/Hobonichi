---
tags: [hobonichi, phase-report]
---

# Phase 9C report — Advanced backup

**Date:** 2026-12-31  
**App version:** 0.15.0  
**Status:** Ready for verification on Windows.

## Delivered

### Backend

- `features/backup/crypto.rs` — `MHBKENC1` envelope, AES-256-GCM, Argon2id passphrase KDF.
- `features/backup/incremental.rs` — changed-file filter vs parent manifest; `chain_root_id`.
- `features/backup/chain.rs` — resolve backup chain for restore; warnings when parents missing.
- Manifest fields: `parent_backup_id`, `chain_root_id`, `encrypted`.
- `RestoreScope` + filtered ZIP extract + partial `activate_staged_workspace`.
- `verify_archive` / `read_manifest_for_archive` password-aware; encrypted verify via temp plain ZIP.
- `CreateBackupInput`: `parentArchivePath`, `encryptionPassword`; restore execute/preview scope + password.
- Tests: `crypto::encrypt_decrypt_roundtrip`, `encrypted_backup_restore_roundtrip`, existing `full_backup_restore_roundtrip`.

### Frontend

- `BackupRecoveryPanel.vue` — full/incremental, parent archive picker, encryption password, restore scope checkboxes, decryption password + refresh preview, encrypted column in history.
- Types/API: `RestoreScope`, `VerifyBackupInput`, extended create/restore/preview payloads.

## Verify on Windows

```bash
npm install
npm run build
cd src-tauri && cargo test disaster_recovery_tests crypto::tests && cd ..
npm run tauri dev
```

### Smoke checklist

1. **Full + encrypted** — Settings → Backup & recovery → encryption password → backup → verify (password) → restore preview → confirm (restart).
2. **Incremental** — full backup → edit a note → incremental with that archive as parent → verify → restore preview shows chain length ≥ 2.
3. **Selective restore** — uncheck e.g. SQL scripts → restore → after restart, SQL folder unchanged, selected areas updated.
4. Scheduled automation (9B) still runs; encrypted archives list via sidecar manifest in retention.

**Agent note:** `npm run build` and `cargo test` were not run in the Linux agent sandbox (no `node.exe` / `cargo`).

## Security notes

- Passphrase is never persisted in SQLite or sidecar.
- Losing the passphrase makes encrypted archives unrecoverable.

## Exit criteria

- Build + tests pass locally.
- Encrypted + incremental + selective restore smoke without data loss on a test workspace.