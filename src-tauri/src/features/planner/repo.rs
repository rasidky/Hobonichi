use chrono::{SecondsFormat, Utc};
use rusqlite::{params, Connection, Row};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::features::planner::models::{ActivityTimelineItem, Habit, MoodEntry};

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn list_habits(conn: &Connection, log_date: &str) -> AppResult<Vec<Habit>> {
    let mut stmt = conn.prepare(
        "SELECT h.id, h.name, h.color, h.sort_order, h.created_at, h.updated_at, h.archived_at,
                COALESCE(l.completed, 0) AS completed_today
         FROM habits h
         LEFT JOIN habit_logs l ON l.habit_id = h.id AND l.log_date = ?1
         WHERE h.archived_at IS NULL
         ORDER BY h.sort_order ASC, h.name COLLATE NOCASE ASC",
    )?;
    let rows = stmt.query_map([log_date], map_habit_row)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}

fn map_habit_row(row: &Row<'_>) -> rusqlite::Result<Habit> {
    Ok(Habit {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        sort_order: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
        archived_at: row.get(6)?,
        completed_today: row.get::<_, i64>(7)? != 0,
    })
}

pub fn insert_habit(conn: &Connection, name: &str, color: &str) -> AppResult<Habit> {
    let id = new_id();
    let ts = now_iso();
    let order: i64 = conn.query_row(
        "SELECT COUNT(1) FROM habits WHERE archived_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    conn.execute(
        "INSERT INTO habits (id, name, color, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, name, color, order, ts, ts],
    )?;
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let mut habits = list_habits(conn, &today)?;
    habits
        .into_iter()
        .find(|h| h.id == id)
        .ok_or_else(|| AppError::msg("habit insert failed"))
}

pub fn update_habit(conn: &Connection, id: &str, name: Option<&str>, color: Option<&str>, sort: Option<i64>) -> AppResult<Habit> {
    let row = conn.query_row(
        "SELECT name, color, sort_order FROM habits WHERE id = ?1 AND archived_at IS NULL",
        [id],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)),
    )
    .map_err(|_| AppError::not_found("habit not found"))?;
    let (mut n, mut c, mut s) = row;
    if let Some(v) = name {
        n = v.to_string();
    }
    if let Some(v) = color {
        c = v.to_string();
    }
    if let Some(v) = sort {
        s = v;
    }
    let ts = now_iso();
    conn.execute(
        "UPDATE habits SET name = ?2, color = ?3, sort_order = ?4, updated_at = ?5 WHERE id = ?1",
        params![id, n, c, s, ts],
    )?;
    let today = Utc::now().format("%Y-%m-%d").to_string();
    list_habits(conn, &today)?
        .into_iter()
        .find(|h| h.id == id)
        .ok_or_else(|| AppError::not_found("habit not found"))
}

pub fn archive_habit(conn: &Connection, id: &str) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE habits SET archived_at = ?2, updated_at = ?2 WHERE id = ?1 AND archived_at IS NULL",
        params![id, now_iso()],
    )?;
    if n == 0 {
        return Err(AppError::not_found("habit not found"));
    }
    Ok(())
}

pub fn set_habit_log(conn: &Connection, habit_id: &str, log_date: &str, completed: bool) -> AppResult<()> {
    conn.execute(
        "INSERT INTO habit_logs (habit_id, log_date, completed) VALUES (?1, ?2, ?3)
         ON CONFLICT(habit_id, log_date) DO UPDATE SET completed = excluded.completed",
        params![habit_id, log_date, if completed { 1 } else { 0 }],
    )?;
    Ok(())
}

pub fn count_active_habits(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM habits WHERE archived_at IS NULL",
        [],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn count_habits_done_on(conn: &Connection, log_date: &str) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM habit_logs l
         INNER JOIN habits h ON h.id = l.habit_id AND h.archived_at IS NULL
         WHERE l.log_date = ?1 AND l.completed = 1",
        [log_date],
        |r| r.get(0),
    )
    .map_err(Into::into)
}

pub fn get_mood(conn: &Connection, entry_date: &str) -> AppResult<Option<MoodEntry>> {
    let mut stmt = conn.prepare(
        "SELECT entry_date, mood, note, updated_at FROM mood_entries WHERE entry_date = ?1",
    )?;
    let mut rows = stmt.query([entry_date])?;
    if let Some(row) = rows.next()? {
        return Ok(Some(MoodEntry {
            entry_date: row.get(0)?,
            mood: row.get(1)?,
            note: row.get(2)?,
            updated_at: row.get(3)?,
        }));
    }
    Ok(None)
}

pub fn set_mood(conn: &Connection, entry_date: &str, mood: i64, note: &str) -> AppResult<MoodEntry> {
    let ts = now_iso();
    conn.execute(
        "INSERT INTO mood_entries (entry_date, mood, note, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(entry_date) DO UPDATE SET mood = excluded.mood, note = excluded.note, updated_at = excluded.updated_at",
        params![entry_date, mood, note, ts],
    )?;
    get_mood(conn, entry_date)?.ok_or_else(|| AppError::msg("mood upsert failed"))
}

pub fn activity_timeline(conn: &Connection, limit: i64) -> AppResult<Vec<ActivityTimelineItem>> {
    let lim = limit.clamp(1, 100);
    let sql = format!(
        "SELECT * FROM (
            SELECT id, 'note' AS entity_type, id AS entity_id, title, 'updated' AS action, updated_at AS occurred_at
            FROM notes WHERE deleted_at IS NULL
            UNION ALL
            SELECT id, 'task', id, title, status, updated_at FROM tasks WHERE deleted_at IS NULL
            UNION ALL
            SELECT id, 'journal', id, COALESCE(NULLIF(title, ''), entry_date), 'updated', COALESCE(updated_at, entry_date)
            FROM journal_entries WHERE deleted_at IS NULL
            UNION ALL
            SELECT id, 'event', id, title, 'updated', updated_at FROM calendar_events WHERE deleted_at IS NULL
            UNION ALL
            SELECT id, 'file', id, display_name, 'updated', updated_at FROM files WHERE deleted_at IS NULL
            UNION ALL
            SELECT CAST(id AS TEXT), entity_type, entity_id, action, action, created_at FROM activity_log
        )
        ORDER BY occurred_at DESC
        LIMIT {lim}"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        Ok(ActivityTimelineItem {
            id: row.get::<_, String>(0)?,
            entity_type: row.get(1)?,
            entity_id: row.get(2)?,
            title: row.get(3)?,
            action: row.get(4)?,
            occurred_at: row.get(5)?,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AppError::msg(e.to_string()))
}

pub fn reminder_already_fired(
    conn: &Connection,
    event_id: &str,
    occurrence_start: &str,
    minutes_before: i64,
) -> AppResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(1) FROM calendar_reminder_fires
         WHERE event_id = ?1 AND occurrence_start = ?2 AND minutes_before = ?3",
        params![event_id, occurrence_start, minutes_before],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub fn record_reminder_fired(
    conn: &Connection,
    event_id: &str,
    occurrence_start: &str,
    minutes_before: i64,
) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO calendar_reminder_fires (event_id, occurrence_start, minutes_before, fired_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![event_id, occurrence_start, minutes_before, now_iso()],
    )?;
    Ok(())
}