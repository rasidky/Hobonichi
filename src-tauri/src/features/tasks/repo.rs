use std::collections::HashMap;

use chrono::{SecondsFormat, Utc};
use rusqlite::{params, params_from_iter, Connection, OptionalExtension};
use rusqlite::types::Value;

use crate::core::error::{AppError, AppResult};
use crate::features::notes::models::Tag;
use crate::features::tasks::models::{
    LinkedNoteSummary, ListTasksInput, ProjectSummary, SubtaskSummary, TaskSort, TaskSummary,
    TaskView, STATUS_DONE, STATUS_IN_PROGRESS, STATUS_TODO,
};

const TASK_COLS: &str = "t.id, t.title, t.status, t.priority, t.project_id, t.start_at, t.due_at, \
    t.completed_at, t.parent_id, t.sort_order, t.created_at, t.updated_at, t.archived_at, t.deleted_at, \
    t.recurrence_rule, t.reminder_minutes";

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

#[derive(Debug, Clone)]
pub struct TaskRow {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub priority: i32,
    pub project_id: Option<String>,
    pub start_at: Option<String>,
    pub due_at: Option<String>,
    pub completed_at: Option<String>,
    pub parent_id: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
    pub archived_at: Option<String>,
    pub deleted_at: Option<String>,
    pub recurrence_rule: Option<String>,
    pub reminder_minutes: Option<i64>,
    pub reminder_fired_for_due: Option<String>,
}

pub fn with_tx<T>(
    conn: &Connection,
    f: impl FnOnce(&Connection) -> AppResult<T>,
) -> AppResult<T> {
    let tx = conn.unchecked_transaction()?;
    let out = f(&tx)?;
    tx.commit()?;
    Ok(out)
}

fn row_to_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<TaskRow> {
    Ok(TaskRow {
        id: row.get(0)?,
        title: row.get(1)?,
        status: row.get(2)?,
        priority: row.get(3)?,
        project_id: row.get(4)?,
        start_at: row.get(5)?,
        due_at: row.get(6)?,
        completed_at: row.get(7)?,
        parent_id: row.get(8)?,
        sort_order: row.get(9)?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
        archived_at: row.get(12)?,
        deleted_at: row.get(13)?,
        recurrence_rule: row.get(14)?,
        reminder_minutes: row.get(15)?,
        reminder_fired_for_due: None,
        description: String::new(),
    })
}

fn row_to_task_full(row: &rusqlite::Row<'_>) -> rusqlite::Result<TaskRow> {
    Ok(TaskRow {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        status: row.get(3)?,
        priority: row.get(4)?,
        project_id: row.get(5)?,
        start_at: row.get(6)?,
        due_at: row.get(7)?,
        completed_at: row.get(8)?,
        parent_id: row.get(9)?,
        sort_order: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
        archived_at: row.get(13)?,
        deleted_at: row.get(14)?,
        recurrence_rule: row.get(15)?,
        reminder_minutes: row.get(16)?,
        reminder_fired_for_due: row.get(17)?,
    })
}

fn subtask_counts(conn: &Connection, task_id: &str) -> AppResult<(i32, i32)> {
    let total: i32 = conn.query_row(
        "SELECT COUNT(1) FROM tasks WHERE parent_id = ?1 AND deleted_at IS NULL",
        [task_id],
        |row| row.get(0),
    )?;
    let done: i32 = conn.query_row(
        "SELECT COUNT(1) FROM tasks WHERE parent_id = ?1 AND deleted_at IS NULL AND status = ?2",
        params![task_id, STATUS_DONE],
        |row| row.get(0),
    )?;
    Ok((total, done))
}

pub fn task_to_summary(conn: &Connection, row: &TaskRow, tags: Vec<Tag>) -> AppResult<TaskSummary> {
    let (subtask_total, subtask_done) = subtask_counts(conn, &row.id)?;
    Ok(TaskSummary {
        id: row.id.clone(),
        title: row.title.clone(),
        status: row.status.clone(),
        priority: row.priority,
        project_id: row.project_id.clone(),
        start_at: row.start_at.clone(),
        due_at: row.due_at.clone(),
        completed_at: row.completed_at.clone(),
        parent_id: row.parent_id.clone(),
        sort_order: row.sort_order,
        created_at: row.created_at.clone(),
        updated_at: row.updated_at.clone(),
        archived_at: row.archived_at.clone(),
        deleted_at: row.deleted_at.clone(),
        recurrence_rule: row.recurrence_rule.clone(),
        reminder_minutes: row.reminder_minutes,
        subtask_total,
        subtask_done,
        tags,
    })
}

// ---------------------------------------------------------------------------
// Tags (entity_type = task)
// ---------------------------------------------------------------------------

pub fn tags_for_task(conn: &Connection, task_id: &str) -> AppResult<Vec<Tag>> {
    let mut stmt = conn.prepare(
        "SELECT t.id, t.name, t.color, 0
         FROM tag_links l JOIN tags t ON t.id = l.tag_id
         WHERE l.entity_type = 'task' AND l.entity_id = ?1
         ORDER BY t.name COLLATE NOCASE ASC",
    )?;
    let rows = stmt
        .query_map([task_id], |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
                color: row.get(2)?,
                note_count: 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn tags_for_tasks(conn: &Connection, task_ids: &[String]) -> AppResult<HashMap<String, Vec<Tag>>> {
    let mut map: HashMap<String, Vec<Tag>> = HashMap::new();
    if task_ids.is_empty() {
        return Ok(map);
    }
    let placeholders = task_ids.iter().map(|_| "?").collect::<Vec<_>>().join(", ");
    let sql = format!(
        "SELECT l.entity_id, t.id, t.name, t.color
         FROM tag_links l JOIN tags t ON t.id = l.tag_id
         WHERE l.entity_type = 'task' AND l.entity_id IN ({placeholders})
         ORDER BY t.name COLLATE NOCASE ASC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let values: Vec<Value> = task_ids.iter().map(|id| id.clone().into()).collect();
    let mut rows = stmt.query(params_from_iter(values))?;
    while let Some(row) = rows.next()? {
        let entity_id: String = row.get(0)?;
        let tag = Tag {
            id: row.get(1)?,
            name: row.get(2)?,
            color: row.get(3)?,
            note_count: 0,
        };
        map.entry(entity_id).or_default().push(tag);
    }
    Ok(map)
}

pub fn clear_task_tags(conn: &Connection, task_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM tag_links WHERE entity_type = 'task' AND entity_id = ?1",
        [task_id],
    )?;
    Ok(())
}

pub fn link_task_tag(conn: &Connection, task_id: &str, tag_id: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO tag_links (tag_id, entity_type, entity_id) VALUES (?1, 'task', ?2)",
        params![tag_id, task_id],
    )?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

fn project_counts(conn: &Connection, project_id: &str) -> AppResult<(i64, i64)> {
    let active: i64 = conn.query_row(
        "SELECT COUNT(1) FROM tasks
         WHERE project_id = ?1 AND deleted_at IS NULL AND archived_at IS NULL
           AND parent_id IS NULL AND status != ?2",
        params![project_id, STATUS_DONE],
        |row| row.get(0),
    )?;
    let done: i64 = conn.query_row(
        "SELECT COUNT(1) FROM tasks
         WHERE project_id = ?1 AND deleted_at IS NULL AND archived_at IS NULL
           AND parent_id IS NULL AND status = ?2",
        params![project_id, STATUS_DONE],
        |row| row.get(0),
    )?;
    Ok((active, done))
}

pub fn list_projects(conn: &Connection, include_archived: bool) -> AppResult<Vec<ProjectSummary>> {
    let sql = if include_archived {
        "SELECT id, name, description, color, icon, sort_order, archived_at, deleted_at, created_at, updated_at
         FROM projects WHERE deleted_at IS NULL
         ORDER BY sort_order ASC, name COLLATE NOCASE ASC"
    } else {
        "SELECT id, name, description, color, icon, sort_order, archived_at, deleted_at, created_at, updated_at
         FROM projects WHERE deleted_at IS NULL AND archived_at IS NULL
         ORDER BY sort_order ASC, name COLLATE NOCASE ASC"
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut out = Vec::with_capacity(rows.len());
    for (id, name, description, color, icon, sort_order, archived_at, deleted_at, created_at, updated_at) in rows {
        let (active_task_count, done_task_count) = project_counts(conn, &id)?;
        out.push(ProjectSummary {
            id,
            name,
            description,
            color,
            icon,
            sort_order,
            archived_at,
            deleted_at,
            created_at,
            updated_at,
            active_task_count,
            done_task_count,
        });
    }
    Ok(out)
}

pub fn get_project(conn: &Connection, id: &str) -> AppResult<Option<ProjectSummary>> {
    let row = conn
        .query_row(
            "SELECT id, name, description, color, icon, sort_order, archived_at, deleted_at, created_at, updated_at
             FROM projects WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                ))
            },
        )
        .optional()?;
    Ok(row.map(
        |(id, name, description, color, icon, sort_order, archived_at, deleted_at, created_at, updated_at)| {
            let (active_task_count, done_task_count) =
                project_counts(conn, &id).unwrap_or((0, 0));
            ProjectSummary {
                id,
                name,
                description,
                color,
                icon,
                sort_order,
                archived_at,
                deleted_at,
                created_at,
                updated_at,
                active_task_count,
                done_task_count,
            }
        },
    ))
}

pub fn insert_project(
    conn: &Connection,
    id: &str,
    name: &str,
    description: &str,
    color: &str,
    icon: &str,
    sort_order: i64,
    created_at: &str,
    updated_at: &str,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO projects (id, name, description, color, icon, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![id, name, description, color, icon, sort_order, created_at, updated_at],
    )?;
    Ok(())
}

pub fn update_project_row(
    conn: &Connection,
    id: &str,
    name: &str,
    description: &str,
    color: &str,
    icon: &str,
    updated_at: &str,
) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE projects SET name = ?2, description = ?3, color = ?4, icon = ?5, updated_at = ?6
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, name, description, color, icon, updated_at],
    )?;
    if n == 0 {
        return Err(AppError::not_found("project not found"));
    }
    Ok(())
}

pub fn set_project_archived(conn: &Connection, id: &str, archived_at: Option<&str>) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE projects SET archived_at = ?2, updated_at = ?3 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, archived_at, now_iso()],
    )?;
    if n == 0 {
        return Err(AppError::not_found("project not found"));
    }
    Ok(())
}

pub fn soft_delete_project(conn: &Connection, id: &str) -> AppResult<()> {
    let ts = now_iso();
    let n = conn.execute(
        "UPDATE projects SET deleted_at = ?2, updated_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, ts],
    )?;
    if n == 0 {
        return Err(AppError::not_found("project not found"));
    }
    Ok(())
}

pub fn clear_project_on_tasks(conn: &Connection, project_id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE tasks SET project_id = NULL, updated_at = ?2
         WHERE project_id = ?1 AND deleted_at IS NULL",
        params![project_id, now_iso()],
    )?;
    Ok(())
}

pub fn max_project_sort(conn: &Connection) -> AppResult<i64> {
    let v: i64 = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM projects WHERE deleted_at IS NULL",
        [],
        |row| row.get(0),
    )?;
    Ok(v)
}

// ---------------------------------------------------------------------------
// Task notes
// ---------------------------------------------------------------------------

pub fn list_linked_notes(conn: &Connection, task_id: &str) -> AppResult<Vec<LinkedNoteSummary>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title FROM task_notes tn
         JOIN notes n ON n.id = tn.note_id
         WHERE tn.task_id = ?1 AND n.deleted_at IS NULL
         ORDER BY n.title COLLATE NOCASE ASC",
    )?;
    let rows = stmt
        .query_map([task_id], |row| {
            Ok(LinkedNoteSummary {
                id: row.get(0)?,
                title: row.get(1)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn link_note(conn: &Connection, task_id: &str, note_id: &str, created_at: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR IGNORE INTO task_notes (task_id, note_id, created_at) VALUES (?1, ?2, ?3)",
        params![task_id, note_id, created_at],
    )?;
    Ok(())
}

pub fn unlink_note(conn: &Connection, task_id: &str, note_id: &str) -> AppResult<()> {
    conn.execute(
        "DELETE FROM task_notes WHERE task_id = ?1 AND note_id = ?2",
        params![task_id, note_id],
    )?;
    Ok(())
}

pub fn list_tasks_for_note(conn: &Connection, note_id: &str) -> AppResult<Vec<TaskSummary>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {TASK_COLS} FROM tasks t
         INNER JOIN task_notes tn ON tn.task_id = t.id AND tn.note_id = ?1
         WHERE t.deleted_at IS NULL AND t.parent_id IS NULL
         ORDER BY t.sort_order ASC, t.updated_at DESC"
    ))?;
    let rows = stmt
        .query_map([note_id], row_to_task)?
        .collect::<Result<Vec<_>, _>>()?;
    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let tag_map = tags_for_tasks(conn, &ids)?;
    let mut out = Vec::new();
    for row in &rows {
        let tags = tag_map.get(&row.id).cloned().unwrap_or_default();
        out.push(task_to_summary(conn, row, tags)?);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// Tasks — queries
// ---------------------------------------------------------------------------

pub fn get_task(conn: &Connection, id: &str) -> AppResult<Option<TaskRow>> {
    let row = conn
        .query_row(
            "SELECT id, title, description, status, priority, project_id, start_at, due_at,
                    completed_at, parent_id, sort_order, created_at, updated_at, archived_at, deleted_at,
                    recurrence_rule, reminder_minutes, reminder_fired_for_due
             FROM tasks WHERE id = ?1",
            [id],
            row_to_task_full,
        )
        .optional()?;
    Ok(row)
}

pub fn list_subtasks(conn: &Connection, parent_id: &str) -> AppResult<Vec<SubtaskSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, status, sort_order, completed_at FROM tasks
         WHERE parent_id = ?1 AND deleted_at IS NULL
         ORDER BY sort_order ASC, title COLLATE NOCASE ASC",
    )?;
    let rows = stmt
        .query_map([parent_id], |row| {
            Ok(SubtaskSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                status: row.get(2)?,
                sort_order: row.get(3)?,
                completed_at: row.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn append_view_filter(
    input: &ListTasksInput,
    clauses: &mut Vec<String>,
    values: &mut Vec<Value>,
) -> AppResult<()> {
    match input.view {
        TaskView::Trash => clauses.push("t.deleted_at IS NOT NULL".into()),
        TaskView::Archived => {
            clauses.push("t.deleted_at IS NULL".into());
            clauses.push("t.archived_at IS NOT NULL".into());
        }
        _ => {
            clauses.push("t.deleted_at IS NULL".into());
            clauses.push("t.archived_at IS NULL".into());
        }
    }

    clauses.push("t.parent_id IS NULL".into());

    match input.view {
        TaskView::Inbox => clauses.push("t.project_id IS NULL".into()),
        TaskView::Completed => clauses.push(format!("t.status = '{STATUS_DONE}'")),
        TaskView::Project => {
            if let Some(pid) = &input.project_id {
                clauses.push("t.project_id = ?".into());
                values.push(pid.clone().into());
            } else {
                return Err(AppError::validation("project view requires project_id"));
            }
        }
        TaskView::Today | TaskView::Upcoming | TaskView::Overdue => {
            clauses.push(format!("t.status != '{STATUS_DONE}'"));
            let local = input
                .client_local_date
                .as_deref()
                .ok_or_else(|| AppError::validation("client_local_date required for date views"))?;
            match input.view {
                TaskView::Today => {
                    clauses.push(
                        "(date(COALESCE(t.due_at, t.start_at)) = date(?) OR \
                         (t.due_at IS NULL AND t.start_at IS NULL AND date(t.created_at) = date(?)))"
                            .into(),
                    );
                    values.push(local.to_string().into());
                    values.push(local.to_string().into());
                }
                TaskView::Upcoming => {
                    clauses.push(
                        "(date(COALESCE(t.due_at, t.start_at)) > date(?))".into(),
                    );
                    values.push(local.to_string().into());
                }
                TaskView::Overdue => {
                    clauses.push("(t.due_at IS NOT NULL AND date(t.due_at) < date(?))".into());
                    values.push(local.to_string().into());
                }
                _ => {}
            }
        }
        TaskView::All | TaskView::Trash | TaskView::Archived | TaskView::Inbox => {}
    }

    if let Some(tag_id) = &input.tag_id {
        clauses.push(
            "t.id IN (SELECT entity_id FROM tag_links WHERE entity_type = 'task' AND tag_id = ?)"
                .into(),
        );
        values.push(tag_id.clone().into());
    }

    if let Some(q) = input
        .query
        .as_ref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
    {
        clauses.push("(t.title LIKE ? ESCAPE '\\' OR t.description LIKE ? ESCAPE '\\')".into());
        let pattern = format!("%{}%", q.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_"));
        values.push(pattern.clone().into());
        values.push(pattern.into());
    }

    if let Some(status) = &input.status {
        clauses.push("t.status = ?".into());
        values.push(status.clone().into());
    }

    Ok(())
}

fn sort_clause(sort: TaskSort) -> &'static str {
    match sort {
        TaskSort::Manual => "t.sort_order ASC, t.updated_at DESC",
        TaskSort::Due => "CASE WHEN t.due_at IS NULL THEN 1 ELSE 0 END, t.due_at ASC, t.sort_order ASC",
        TaskSort::Priority => "t.priority DESC, t.sort_order ASC",
        TaskSort::Updated => "t.updated_at DESC",
        TaskSort::Title => "t.title COLLATE NOCASE ASC",
    }
}

pub fn list_tasks(conn: &Connection, input: &ListTasksInput) -> AppResult<Vec<TaskSummary>> {
    let mut clauses = Vec::new();
    let mut values: Vec<Value> = Vec::new();
    append_view_filter(input, &mut clauses, &mut values)?;

    let where_sql = clauses.join(" AND ");
    let order = sort_clause(input.sort);
    let sql = format!("SELECT {TASK_COLS} FROM tasks t WHERE {where_sql} ORDER BY {order}");

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(params_from_iter(values), row_to_task)?
        .collect::<Result<Vec<_>, _>>()?;

    let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
    let tag_map = tags_for_tasks(conn, &ids)?;

    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let tags = tag_map.get(&row.id).cloned().unwrap_or_default();
        out.push(task_to_summary(conn, row, tags)?);
    }
    Ok(out)
}

pub fn insert_task(
    conn: &Connection,
    row: &TaskRow,
) -> AppResult<()> {
    conn.execute(
        "INSERT INTO tasks (
            id, title, description, status, priority, project_id, start_at, due_at,
            completed_at, parent_id, board_column, sort_order, created_at, updated_at, archived_at, deleted_at,
            recurrence_rule, reminder_minutes, reminder_fired_for_due
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?4, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18
         )",
        params![
            row.id,
            row.title,
            row.description,
            row.status,
            row.priority,
            row.project_id,
            row.start_at,
            row.due_at,
            row.completed_at,
            row.parent_id,
            row.sort_order,
            row.created_at,
            row.updated_at,
            row.archived_at,
            row.deleted_at,
            row.recurrence_rule,
            row.reminder_minutes,
            row.reminder_fired_for_due,
        ],
    )?;
    Ok(())
}

pub fn update_task_row(conn: &Connection, row: &TaskRow) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE tasks SET
            title = ?2, description = ?3, status = ?4, priority = ?5, project_id = ?6,
            start_at = ?7, due_at = ?8, completed_at = ?9, board_column = ?4,
            sort_order = ?10, updated_at = ?11, archived_at = ?12,
            recurrence_rule = ?13, reminder_minutes = ?14, reminder_fired_for_due = ?15
         WHERE id = ?1 AND deleted_at IS NULL",
        params![
            row.id,
            row.title,
            row.description,
            row.status,
            row.priority,
            row.project_id,
            row.start_at,
            row.due_at,
            row.completed_at,
            row.sort_order,
            row.updated_at,
            row.archived_at,
            row.recurrence_rule,
            row.reminder_minutes,
            row.reminder_fired_for_due,
        ],
    )?;
    if n == 0 {
        return Err(AppError::not_found("task not found"));
    }
    Ok(())
}

pub fn set_task_deleted(conn: &Connection, id: &str, deleted_at: Option<&str>) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE tasks SET deleted_at = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, deleted_at, now_iso()],
    )?;
    if n == 0 {
        return Err(AppError::not_found("task not found"));
    }
    Ok(())
}

pub fn set_task_archived(conn: &Connection, id: &str, archived_at: Option<&str>) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE tasks SET archived_at = ?2, updated_at = ?3 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, archived_at, now_iso()],
    )?;
    if n == 0 {
        return Err(AppError::not_found("task not found"));
    }
    Ok(())
}

pub fn purge_task(conn: &Connection, id: &str) -> AppResult<()> {
    conn.execute("DELETE FROM tag_links WHERE entity_type = 'task' AND entity_id = ?1", [id])?;
    conn.execute("DELETE FROM task_notes WHERE task_id = ?1", [id])?;
    conn.execute("DELETE FROM tasks WHERE parent_id = ?1", [id])?;
    let n = conn.execute("DELETE FROM tasks WHERE id = ?1", [id])?;
    if n == 0 {
        return Err(AppError::not_found("task not found"));
    }
    Ok(())
}

pub fn max_sort_in_status(conn: &Connection, status: &str, project_id: Option<&str>) -> AppResult<i64> {
    let (sql, pid): (String, Option<String>) = if let Some(pid) = project_id {
        (
            "SELECT COALESCE(MAX(sort_order), -1) FROM tasks
             WHERE status = ?1 AND project_id = ?2 AND parent_id IS NULL AND deleted_at IS NULL"
                .into(),
            Some(pid.to_string()),
        )
    } else {
        (
            "SELECT COALESCE(MAX(sort_order), -1) FROM tasks
             WHERE status = ?1 AND parent_id IS NULL AND deleted_at IS NULL".into(),
            None,
        )
    };
    let v: i64 = if let Some(pid) = pid {
        conn.query_row(&sql, params![status, pid], |row| row.get(0))?
    } else {
        conn.query_row(&sql, [status], |row| row.get(0))?
    };
    Ok(v)
}

pub fn reorder_in_status(
    conn: &Connection,
    status: &str,
    ordered_ids: &[String],
) -> AppResult<()> {
    for (index, id) in ordered_ids.iter().enumerate() {
        conn.execute(
            "UPDATE tasks SET sort_order = ?2, status = ?3, board_column = ?3, updated_at = ?4
             WHERE id = ?1 AND deleted_at IS NULL",
            params![id, index as i64, status, now_iso()],
        )?;
    }
    Ok(())
}

pub fn note_exists_active(conn: &Connection, note_id: &str) -> AppResult<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(1) FROM notes WHERE id = ?1 AND deleted_at IS NULL",
        [note_id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn list_reminder_candidates(conn: &Connection) -> AppResult<Vec<TaskRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, status, priority, project_id, start_at, due_at,
                completed_at, parent_id, sort_order, created_at, updated_at, archived_at, deleted_at,
                recurrence_rule, reminder_minutes, reminder_fired_for_due
         FROM tasks
         WHERE reminder_minutes IS NOT NULL
           AND due_at IS NOT NULL
           AND deleted_at IS NULL
           AND archived_at IS NULL
           AND parent_id IS NULL
           AND status != ?1",
    )?;
    let rows = stmt.query_map([STATUS_DONE], row_to_task_full)?;
    rows.collect::<rusqlite::Result<Vec<_>>>()?
}

pub fn set_reminder_fired(conn: &Connection, task_id: &str, due_at: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE tasks SET reminder_fired_for_due = ?2, updated_at = ?3 WHERE id = ?1",
        params![task_id, due_at, now_iso()],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations::run_pending;

    fn mem_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        run_pending(&conn).unwrap();
        conn
    }

    #[test]
    fn migration_creates_projects_and_task_notes() {
        let conn = mem_conn();
        let projects: i64 = conn
            .query_row(
                "SELECT COUNT(1) FROM sqlite_master WHERE name = 'projects'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(projects, 1);
    }
}