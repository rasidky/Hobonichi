use std::path::Path;

use crate::core::paths::WorkspacePaths;
use crate::db::connection::Database;
use crate::features::backup::config_repo;
use crate::features::backup::models::{IntegrityFinding, IntegrityReport};
use crate::features::backup::snapshot::integrity_check;
use crate::features::search::service as search_service;

fn push(
    findings: &mut Vec<IntegrityFinding>,
    severity: &str,
    code: &str,
    message: impl Into<String>,
    suggestion: Option<&str>,
) {
    findings.push(IntegrityFinding {
        severity: severity.into(),
        code: code.into(),
        message: message.into(),
        suggestion: suggestion.map(String::from),
    });
}

pub fn run_integrity_report(paths: &WorkspacePaths, database: &Database) -> IntegrityReport {
    let mut findings = Vec::new();
    let mut passed = 0u32;
    let mut failed = 0u32;

    let mut record_fail = |sev: &str, code: &str, msg: String, sug: Option<&str>| {
        failed += 1;
        push(&mut findings, sev, code, msg, sug);
    };
    let mut record_pass = || passed += 1;

    for (name, dir) in [
        ("notes", &paths.notes),
        ("sql", &paths.sql),
        ("journal", &paths.journal),
        ("attachments", &paths.attachments),
    ] {
        if dir.is_dir() {
            record_pass();
        } else {
            record_fail(
                "error",
                "dir_missing",
                format!("missing directory: {name}"),
                Some("Create the folder or restore from backup"),
            );
        }
    }

    if paths.database_exists() {
        match database.with_conn(integrity_check) {
            Ok(true) => record_pass(),
            Ok(false) => record_fail(
                "critical",
                "db_integrity",
                "database integrity_check failed".into(),
                Some("Restore from a verified backup"),
            ),
            Err(err) => record_fail("critical", "db_open", err.to_string(), None),
        }
    } else {
        record_fail(
            "critical",
            "db_missing",
            "database file not found".into(),
            Some("Restore workspace from backup"),
        );
    }

    let _ = database.with_conn(|conn| {
        let notes_count: i64 = conn
            .query_row("SELECT COUNT(1) FROM notes WHERE deleted_at IS NULL", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        let fts_count: i64 = conn
            .query_row("SELECT COUNT(1) FROM notes_fts", [], |r| r.get(0))
            .unwrap_or(0);
        if notes_count == fts_count || fts_count == 0 {
            passed += 1;
        } else {
            failed += 1;
            push(
                &mut findings,
                "warning",
                "notes_fts_drift",
                format!("notes ({notes_count}) vs notes_fts ({fts_count}) row count mismatch"),
                Some("Run global search reindex from command palette"),
            );
        }

        let mut disk_missing = 0i64;
        if let Ok(mut stmt) =
            conn.prepare("SELECT file_path FROM notes WHERE deleted_at IS NULL LIMIT 500")
        {
            let rows = stmt.query_map([], |row| row.get::<_, String>(0));
            if let Ok(rows) = rows {
                for row in rows.flatten() {
                    if !paths.notes.join(&row).is_file() {
                        disk_missing += 1;
                    }
                }
            }
        }
        if disk_missing == 0 {
            passed += 1;
        } else {
            failed += 1;
            push(
                &mut findings,
                "warning",
                "note_file_missing",
                format!("{disk_missing} note file(s) missing on disk (sampled)"),
                Some("Restore from backup or resync note files"),
            );
        }
        Ok(())
    });

    match database.with_conn(|conn| search_service::sync_derived_indices(conn, paths)) {
        Ok(_) => record_pass(),
        Err(err) => record_fail("info", "search_sync", err.to_string(), None),
    }

    if let Ok(dests) = database.with_conn(config_repo::list_destinations) {
        if dests.is_empty() {
            record_fail(
                "info",
                "no_destinations",
                "no backup destinations configured".into(),
                Some("Add a destination in Settings"),
            );
        } else {
            for dest in dests.iter().filter(|d| d.enabled) {
                if Path::new(&dest.path).is_dir() {
                    record_pass();
                } else {
                    record_fail(
                        "error",
                        "dest_unavailable",
                        format!("backup destination unavailable: {}", dest.path),
                        Some("Reconnect drive or update destination path"),
                    );
                }
            }
        }
    }

    if paths.backups.is_dir() {
        record_pass();
    }

    IntegrityReport {
        findings,
        checks_passed: passed,
        checks_failed: failed,
    }
}
