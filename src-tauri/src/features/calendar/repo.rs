use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::features::calendar::models::{
    CalendarCategory, CalendarEventDetail, CalendarEventSummary, CalendarTaskOccurrence, EventReminder,
};

pub struct EventRow {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category_id: Option<String>,
    pub project_id: Option<String>,
    pub location: String,
    pub all_day: bool,
    pub start_at: String,
    pub end_at: String,
    pub timezone: String,
    pub recurrence_rule: Option<String>,
    pub recurrence_parent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

fn map_summary(row: &EventRow) -> CalendarEventSummary {
    CalendarEventSummary {
        id: row.id.clone(),
        title: row.title.clone(),
        category_id: row.category_id.clone(),
        project_id: row.project_id.clone(),
        all_day: row.all_day,
        start_at: row.start_at.clone(),
        end_at: row.end_at.clone(),
        timezone: row.timezone.clone(),
        location: row.location.clone(),
        has_recurrence: row.recurrence_rule.is_some(),
    }
}

pub fn list_categories(conn: &Connection) -> AppResult<Vec<CalendarCategory>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, color, sort_order FROM calendar_categories ORDER BY sort_order ASC, name ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(CalendarCategory {
            id: row.get(0)?,
            name: row.get(1)?,
            color: row.get(2)?,
            sort_order: row.get(3)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn insert_category(conn: &Connection, name: &str, color: &str, sort_order: i64) -> AppResult<CalendarCategory> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO calendar_categories (id, name, color, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id, name, color, sort_order, now],
    )?;
    Ok(CalendarCategory {
        id,
        name: name.to_string(),
        color: color.to_string(),
        sort_order,
    })
}

pub fn update_category(
    conn: &Connection,
    id: &str,
    name: &str,
    color: &str,
) -> AppResult<CalendarCategory> {
    let now = Utc::now().to_rfc3339();
    let updated = conn.execute(
        "UPDATE calendar_categories SET name = ?2, color = ?3, updated_at = ?4 WHERE id = ?1",
        params![id, name, color, now],
    )?;
    if updated == 0 {
        return Err(AppError::not_found("category not found"));
    }
    let mut stmt = conn.prepare(
        "SELECT id, name, color, sort_order FROM calendar_categories WHERE id = ?1",
    )?;
    stmt.query_row([id], |row| {
        Ok(CalendarCategory {
            id: row.get(0)?,
            name: row.get(1)?,
            color: row.get(2)?,
            sort_order: row.get(3)?,
        })
    })
    .map_err(Into::into)
}

pub fn delete_category(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE calendar_events SET category_id = NULL WHERE category_id = ?1",
        [id],
    )?;
    let n = conn.execute("DELETE FROM calendar_categories WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found("category not found"));
    }
    Ok(())
}

pub fn load_row(conn: &Connection, id: &str) -> AppResult<EventRow> {
    conn.query_row(
        "SELECT id, title, description, category_id, project_id, location, all_day, start_at, end_at,
                timezone, recurrence_rule, recurrence_parent_id, created_at, updated_at
         FROM calendar_events WHERE id = ?1 AND deleted_at IS NULL",
        [id],
        |row| {
            Ok(EventRow {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                category_id: row.get(3)?,
                project_id: row.get(4)?,
                location: row.get(5)?,
                all_day: row.get::<_, i64>(6)? != 0,
                start_at: row.get(7)?,
                end_at: row.get(8)?,
                timezone: row.get(9)?,
                recurrence_rule: row.get(10)?,
                recurrence_parent_id: row.get(11)?,
                created_at: row.get(12)?,
                updated_at: row.get(13)?,
            })
        },
    )
    .map_err(Into::into)
}

pub fn get_event(conn: &Connection, id: &str) -> AppResult<CalendarEventDetail> {
    let row = load_row(conn, id)?;
    let reminders = list_reminders(conn, id)?;
    Ok(CalendarEventDetail {
        event: map_summary(&row),
        description: row.description,
        recurrence_rule: row.recurrence_rule,
        recurrence_parent_id: row.recurrence_parent_id,
        reminders,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub fn list_reminders(conn: &Connection, event_id: &str) -> AppResult<Vec<EventReminder>> {
    let mut stmt =
        conn.prepare("SELECT id, minutes_before FROM calendar_event_reminders WHERE event_id = ?1")?;
    let rows = stmt.query_map([event_id], |row| {
        Ok(EventReminder {
            id: row.get(0)?,
            minutes_before: row.get(1)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn replace_reminders(conn: &Connection, event_id: &str, minutes: &[i64]) -> AppResult<()> {
    conn.execute(
        "DELETE FROM calendar_event_reminders WHERE event_id = ?1",
        [event_id],
    )?;
    let now = Utc::now().to_rfc3339();
    for m in minutes {
        conn.execute(
            "INSERT INTO calendar_event_reminders (id, event_id, minutes_before, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), event_id, m, now],
        )?;
    }
    Ok(())
}

pub fn insert_event(
    conn: &Connection,
    row: &EventRow,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO calendar_events (
            id, title, description, category_id, project_id, location, all_day, start_at, end_at,
            timezone, recurrence_rule, recurrence_parent_id, is_exception, created_at, updated_at
        ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,0,?13,?14)",
        params![
            row.id,
            row.title,
            row.description,
            row.category_id,
            row.project_id,
            row.location,
            if row.all_day { 1 } else { 0 },
            row.start_at,
            row.end_at,
            row.timezone,
            row.recurrence_rule,
            row.recurrence_parent_id,
            row.created_at,
            row.updated_at,
        ],
    )?;
    Ok(())
}

pub fn update_event_row(conn: &Connection, row: &EventRow) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE calendar_events SET
            title = ?2, description = ?3, category_id = ?4, project_id = ?5, location = ?6,
            all_day = ?7, start_at = ?8, end_at = ?9, timezone = ?10, recurrence_rule = ?11,
            updated_at = ?12
         WHERE id = ?1 AND deleted_at IS NULL",
        params![
            row.id,
            row.title,
            row.description,
            row.category_id,
            row.project_id,
            row.location,
            if row.all_day { 1 } else { 0 },
            row.start_at,
            row.end_at,
            row.timezone,
            row.recurrence_rule,
            row.updated_at,
        ],
    )?;
    if n == 0 {
        return Err(AppError::not_found("event not found"));
    }
    Ok(())
}

pub fn delete_event(conn: &Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE calendar_events SET deleted_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, now],
    )?;
    if n == 0 {
        return Err(AppError::not_found("event not found"));
    }
    Ok(())
}

pub fn list_events_in_range(
    conn: &Connection,
    range_start: &str,
    range_end: &str,
) -> AppResult<Vec<EventRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, category_id, project_id, location, all_day, start_at, end_at,
                timezone, recurrence_rule, recurrence_parent_id, created_at, updated_at
         FROM calendar_events
         WHERE deleted_at IS NULL
           AND (recurrence_rule IS NOT NULL OR (start_at <= ?2 AND end_at >= ?1))",
    )?;
    let rows = stmt.query_map(params![range_start, range_end], |row| {
        Ok(EventRow {
            id: row.get(0)?,
            title: row.get(1)?,
            description: row.get(2)?,
            category_id: row.get(3)?,
            project_id: row.get(4)?,
            location: row.get(5)?,
            all_day: row.get::<_, i64>(6)? != 0,
            start_at: row.get(7)?,
            end_at: row.get(8)?,
            timezone: row.get(9)?,
            recurrence_rule: row.get(10)?,
            recurrence_parent_id: row.get(11)?,
            created_at: row.get(12)?,
            updated_at: row.get(13)?,
        })
    })?;
    rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
}

pub fn category_color(conn: &Connection, id: &str) -> AppResult<Option<String>> {
    conn.query_row(
        "SELECT color FROM calendar_categories WHERE id = ?1",
        [id],
        |row| row.get(0),
    )
    .optional()
    .map_err(Into::into)
}

struct TaskCalRow {
    id: String,
    title: String,
    status: String,
    priority: String,
    project_id: Option<String>,
    start_at: Option<String>,
    due_at: Option<String>,
}

pub fn list_tasks_for_calendar(
    conn: &Connection,
    range_start: &str,
    range_end: &str,
    include_completed: bool,
) -> AppResult<Vec<CalendarTaskOccurrence>> {
    let status_filter = if include_completed {
        ""
    } else {
        " AND t.status != 'done' "
    };
    let sql = format!(
        "SELECT t.id, t.title, t.status, t.priority, t.project_id, t.start_at, t.due_at
         FROM tasks t
         WHERE t.deleted_at IS NULL AND t.archived_at IS NULL {status_filter}
           AND (
             (t.due_at IS NOT NULL AND date(t.due_at) BETWEEN date(?1) AND date(?2))
             OR (t.start_at IS NOT NULL AND date(t.start_at) BETWEEN date(?1) AND date(?2))
           )"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![range_start, range_end], |row| {
        Ok(TaskCalRow {
            id: row.get(0)?,
            title: row.get(1)?,
            status: row.get(2)?,
            priority: row.get(3)?,
            project_id: row.get(4)?,
            start_at: row.get(5)?,
            due_at: row.get(6)?,
        })
    })?;
    let mut merged = Vec::new();
    for row in rows {
        let row = row?;
        if let Some(d) = &row.due_at {
            merged.push(CalendarTaskOccurrence {
                task_id: row.id.clone(),
                title: row.title.clone(),
                kind: "due".into(),
                at: d.clone(),
                all_day: d.len() <= 10,
                status: row.status.clone(),
                priority: row.priority.clone(),
                project_id: row.project_id.clone(),
            });
        }
        if let Some(s) = &row.start_at {
            if row.due_at.as_deref() != Some(s.as_str()) {
                merged.push(CalendarTaskOccurrence {
                    task_id: row.id.clone(),
                    title: row.title.clone(),
                    kind: "start".into(),
                    at: s.clone(),
                    all_day: s.len() <= 10,
                    status: row.status.clone(),
                    priority: row.priority.clone(),
                    project_id: row.project_id.clone(),
                });
            }
        }
    }
    Ok(merged)
}

pub fn count_categories(conn: &Connection) -> AppResult<i64> {
    conn.query_row(
        "SELECT COUNT(1) FROM calendar_categories",
        [],
        |row| row.get(0),
    )
    .map_err(Into::into)
}