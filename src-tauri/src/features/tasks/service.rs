use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::features::notes::models::CreateNoteInput;
use crate::features::notes::repo as notes_repo;
use crate::features::notes::service as notes_service;
use crate::features::tasks::models::*;
use crate::features::calendar::recurrence;
use crate::features::search::repo as search_repo;
use crate::features::tasks::repo::{self, TaskRow};

const MAX_TITLE_LEN: usize = 300;
const MAX_DESC_LEN: usize = 50_000;
const MAX_PROJECT_NAME: usize = 80;

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn normalize_title(raw: &str) -> String {
    let collapsed: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let trimmed = collapsed.trim();
    if trimmed.is_empty() {
        "Untitled task".to_string()
    } else if trimmed.chars().count() > MAX_TITLE_LEN {
        trimmed.chars().take(MAX_TITLE_LEN).collect()
    } else {
        trimmed.to_string()
    }
}

pub fn normalize_status(raw: &str) -> AppResult<String> {
    match raw {
        STATUS_TODO | STATUS_IN_PROGRESS | STATUS_DONE => Ok(raw.to_string()),
        "to_do" | "To Do" => Ok(STATUS_TODO.into()),
        "in progress" | "In Progress" => Ok(STATUS_IN_PROGRESS.into()),
        "Done" => Ok(STATUS_DONE.into()),
        _ => Err(AppError::validation(format!("unknown status '{raw}'"))),
    }
}

pub fn normalize_priority(p: i32) -> AppResult<i32> {
    if (0..=4).contains(&p) {
        Ok(p)
    } else {
        Err(AppError::validation("priority must be between 0 (none) and 4 (urgent)"))
    }
}

fn completion_timestamp(status: &str, existing: Option<&str>) -> Option<String> {
    if status == STATUS_DONE {
        Some(existing.map(|s| s.to_string()).unwrap_or_else(repo::now_iso))
    } else {
        None
    }
}

fn normalize_recurrence(raw: Option<&str>) -> AppResult<Option<String>> {
    let Some(trimmed) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    recurrence::parse_rule(trimmed)?;
    Ok(Some(trimmed.to_string()))
}

fn normalize_reminder_minutes(minutes: Option<i64>, due_at: Option<&str>) -> AppResult<Option<i64>> {
    match minutes {
        None => Ok(None),
        Some(m) if m < 0 || m > 10_080 => {
            Err(AppError::validation("reminder must be between 1 and 10080 minutes (1 week)"))
        }
        Some(m) => {
            if due_at.map(str::trim).is_none_or(|s| s.is_empty()) {
                return Err(AppError::validation("reminder requires a due date"));
            }
            Ok(Some(m))
        }
    }
}

fn parse_naive_due(due: &str) -> AppResult<NaiveDateTime> {
    if due.len() >= 19 && due.contains('T') {
        NaiveDateTime::parse_from_str(&due[..19], "%Y-%m-%dT%H:%M:%S")
            .map_err(|_| AppError::validation("invalid due datetime"))
    } else {
        NaiveDate::parse_from_str(&due[..10.min(due.len())], "%Y-%m-%d")
            .map_err(|_| AppError::validation("invalid due date"))
            .map(|d| d.and_hms_opt(0, 0, 0).expect("midnight"))
    }
}

fn parse_poll_now(now_iso: &str) -> AppResult<NaiveDateTime> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(now_iso) {
        return Ok(dt.naive_utc());
    }
    if now_iso.len() >= 19 {
        if let Ok(dt) = NaiveDateTime::parse_from_str(&now_iso[..19], "%Y-%m-%dT%H:%M:%S") {
            return Ok(dt);
        }
    }
    Err(AppError::validation("nowIso must be an ISO timestamp"))
}

fn reminder_fire_at(due_at: &str, reminder_minutes: i64) -> AppResult<NaiveDateTime> {
    let due = parse_naive_due(due_at)?;
    Ok(due - Duration::minutes(reminder_minutes))
}

/// Mark done or roll a recurring task forward. Returns false when the task stays `done`.
fn apply_completion(conn: &Connection, row: &mut TaskRow) -> AppResult<bool> {
    let due = match row.due_at.as_deref() {
        Some(d) => d,
        None => {
            row.completed_at = Some(
                row.completed_at
                    .clone()
                    .unwrap_or_else(repo::now_iso),
            );
            return Ok(true);
        }
    };
    let rule = match row.recurrence_rule.as_deref() {
        Some(r) => r,
        None => {
            row.completed_at = Some(
                row.completed_at
                    .clone()
                    .unwrap_or_else(repo::now_iso),
            );
            return Ok(true);
        }
    };
    match recurrence::next_due_after_complete(due, rule)? {
        Some(next_due) => {
            row.due_at = Some(next_due);
            row.status = STATUS_TODO.into();
            row.completed_at = None;
            row.reminder_fired_for_due = None;
            row.updated_at = repo::now_iso();
            repo::update_task_row(conn, row)?;
            search_repo::task_fts_upsert(conn, &row.id)?;
            Ok(false)
        }
        None => {
            row.completed_at = Some(
                row.completed_at
                    .clone()
                    .unwrap_or_else(repo::now_iso),
            );
            Ok(true)
        }
    }
}

fn validate_project_id(conn: &Connection, project_id: Option<&str>) -> AppResult<()> {
    if let Some(pid) = project_id {
        if repo::get_project(conn, pid)?.is_none() {
            return Err(AppError::not_found("project not found"));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Projects
// ---------------------------------------------------------------------------

pub fn list_projects(conn: &Connection, include_archived: bool) -> AppResult<Vec<ProjectSummary>> {
    repo::list_projects(conn, include_archived)
}

pub fn create_project(conn: &Connection, input: CreateProjectInput) -> AppResult<ProjectSummary> {
    let name = normalize_project_name(&input.name)?;
    let description = input.description.unwrap_or_default();
    if description.len() > 2000 {
        return Err(AppError::validation("project description is too long"));
    }
    let color = input
        .color
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| "#819477".to_string());
    if !color.starts_with('#') || color.len() != 7 {
        return Err(AppError::validation("project color must look like #rrggbb"));
    }
    let icon = input
        .icon
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| "folder".to_string());
    let id = new_id();
    let ts = repo::now_iso();
    let sort = repo::max_project_sort(conn)? + 1;
    repo::insert_project(
        conn,
        &id,
        &name,
        &description,
        &color.to_ascii_lowercase(),
        &icon,
        sort,
        &ts,
        &ts,
    )?;
    search_repo::project_fts_upsert(conn, &id)?;
    repo::get_project(conn, &id)?.ok_or_else(|| AppError::msg("project insert failed"))
}

fn normalize_project_name(raw: &str) -> AppResult<String> {
    let name = raw.trim();
    if name.is_empty() {
        return Err(AppError::validation("project name is required"));
    }
    if name.chars().count() > MAX_PROJECT_NAME {
        return Err(AppError::validation("project name is too long"));
    }
    Ok(name.to_string())
}

pub fn update_project(conn: &Connection, input: UpdateProjectInput) -> AppResult<ProjectSummary> {
    let name = normalize_project_name(&input.name)?;
    if !input.color.starts_with('#') || input.color.len() != 7 {
        return Err(AppError::validation("project color must look like #rrggbb"));
    }
    let ts = repo::now_iso();
    repo::update_project_row(
        conn,
        &input.id,
        &name,
        &input.description,
        &input.color.to_ascii_lowercase(),
        &input.icon,
        &ts,
    )?;
    search_repo::project_fts_upsert(conn, &input.id)?;
    repo::get_project(conn, &input.id)?.ok_or_else(|| AppError::not_found("project not found"))
}

pub fn archive_project(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_project_archived(conn, id, Some(&repo::now_iso()))
}

pub fn restore_project(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_project_archived(conn, id, None)
}

pub fn delete_project(conn: &Connection, input: DeleteProjectInput) -> AppResult<()> {
    if input.move_tasks_to_inbox {
        repo::clear_project_on_tasks(conn, &input.id)?;
    } else {
        let count: i64 = conn.query_row(
            "SELECT COUNT(1) FROM tasks WHERE project_id = ?1 AND deleted_at IS NULL",
            [&input.id],
            |row| row.get(0),
        )?;
        if count > 0 {
            return Err(AppError::conflict(
                "project still has tasks; move them to the inbox or delete tasks first",
            ));
        }
    }
    repo::soft_delete_project(conn, &input.id)?;
    search_repo::project_fts_delete(conn, &input.id)
}

// ---------------------------------------------------------------------------
// Tasks — read
// ---------------------------------------------------------------------------

pub fn list_tasks(conn: &Connection, input: ListTasksInput) -> AppResult<Vec<TaskSummary>> {
    repo::list_tasks(conn, &input)
}

pub fn get_task(conn: &Connection, id: &str) -> AppResult<TaskDetail> {
    let row = repo::get_task(conn, id)?.ok_or_else(|| AppError::not_found("task not found"))?;
    let tags = repo::tags_for_task(conn, id)?;
    let task = repo::task_to_summary(conn, &row, tags)?;
    let subtasks = repo::list_subtasks(conn, id)?;
    let linked_notes = repo::list_linked_notes(conn, id)?;
    Ok(TaskDetail {
        task,
        description: row.description,
        subtasks,
        linked_notes,
    })
}

pub fn list_tasks_for_note(conn: &Connection, note_id: &str) -> AppResult<Vec<TaskSummary>> {
    if notes_repo::get_note(conn, note_id)?.is_none() {
        return Err(AppError::not_found("note not found"));
    }
    repo::list_tasks_for_note(conn, note_id)
}

// ---------------------------------------------------------------------------
// Tasks — write
// ---------------------------------------------------------------------------

pub fn create_task(conn: &Connection, input: CreateTaskInput) -> AppResult<TaskDetail> {
    let title = normalize_title(&input.title);
    let description = input.description.unwrap_or_default();
    if description.len() > MAX_DESC_LEN {
        return Err(AppError::validation("description is too long"));
    }
    let status = normalize_status(input.status.as_deref().unwrap_or(STATUS_TODO))?;
    let priority = normalize_priority(input.priority.unwrap_or(0))?;
    validate_project_id(conn, input.project_id.as_deref())?;

    if let Some(parent) = &input.parent_id {
        let parent_row = repo::get_task(conn, parent)?.ok_or_else(|| AppError::not_found("parent task not found"))?;
        if parent_row.parent_id.is_some() {
            return Err(AppError::validation("subtasks cannot have children"));
        }
    }

    let id = new_id();
    let ts = repo::now_iso();
    let sort = repo::max_sort_in_status(
        conn,
        &status,
        input.project_id.as_deref(),
    )? + 1;

    let is_subtask = input.parent_id.is_some();
    let recurrence_rule = if is_subtask {
        None
    } else {
        normalize_recurrence(input.recurrence_rule.as_deref())?
    };
    let reminder_minutes = if is_subtask {
        None
    } else {
        normalize_reminder_minutes(input.reminder_minutes, input.due_at.as_deref())?
    };

    let row = TaskRow {
        id: id.clone(),
        title,
        description,
        status: status.clone(),
        priority,
        project_id: input.project_id.clone(),
        start_at: input.start_at.clone(),
        due_at: input.due_at.clone(),
        completed_at: completion_timestamp(&status, None),
        parent_id: input.parent_id.clone(),
        sort_order: sort,
        created_at: ts.clone(),
        updated_at: ts,
        archived_at: None,
        deleted_at: None,
        recurrence_rule,
        reminder_minutes,
        reminder_fired_for_due: None,
    };

    repo::with_tx(conn, |conn| {
        repo::insert_task(conn, &row)?;
        for tag_id in &input.tag_ids {
            notes_repo::get_tag(conn, tag_id)?.ok_or_else(|| AppError::not_found("tag not found"))?;
            repo::link_task_tag(conn, &id, tag_id)?;
        }
        Ok(())
    })?;

    search_repo::task_fts_upsert(conn, &id)?;
    get_task(conn, &id)
}

pub fn update_task(conn: &Connection, input: UpdateTaskInput) -> AppResult<TaskDetail> {
    let mut row = repo::get_task(conn, &input.id)?.ok_or_else(|| AppError::not_found("task not found"))?;
    if row.deleted_at.is_some() {
        return Err(AppError::forbidden("cannot edit a deleted task"));
    }
    if row.parent_id.is_some() {
        return Err(AppError::validation("use subtask update for child tasks"));
    }
    if input.description.len() > MAX_DESC_LEN {
        return Err(AppError::validation("description is too long"));
    }
    let status = normalize_status(&input.status)?;
    validate_project_id(conn, input.project_id.as_deref())?;

    let prev_due = row.due_at.clone();
    let was_done = row.status == STATUS_DONE;
    let becoming_done = status == STATUS_DONE && !was_done;

    row.title = normalize_title(&input.title);
    row.description = input.description;
    row.priority = normalize_priority(input.priority)?;
    row.project_id = input.project_id;
    row.start_at = input.start_at;
    row.due_at = input.due_at;
    row.recurrence_rule = normalize_recurrence(input.recurrence_rule.as_deref())?;
    row.reminder_minutes =
        normalize_reminder_minutes(input.reminder_minutes, row.due_at.as_deref())?;
    if prev_due != row.due_at {
        row.reminder_fired_for_due = None;
    }

    if becoming_done {
        row.status = STATUS_DONE.into();
        row.completed_at = completion_timestamp(STATUS_DONE, row.completed_at.as_deref());
        if !apply_completion(conn, &mut row)? {
            search_repo::task_fts_upsert(conn, &input.id)?;
            return get_task(conn, &input.id);
        }
    } else {
        row.status = status;
        row.completed_at = completion_timestamp(&row.status, row.completed_at.as_deref());
    }
    row.updated_at = repo::now_iso();

    repo::update_task_row(conn, &row)?;
    search_repo::task_fts_upsert(conn, &input.id)?;
    get_task(conn, &input.id)
}

pub fn create_subtask(conn: &Connection, input: CreateSubtaskInput) -> AppResult<SubtaskSummary> {
    let parent = repo::get_task(conn, &input.parent_id)?.ok_or_else(|| AppError::not_found("parent not found"))?;
    if parent.deleted_at.is_some() {
        return Err(AppError::forbidden("parent is deleted"));
    }
    let title = normalize_title(&input.title);
    let id = new_id();
    let ts = repo::now_iso();
    let sort = conn.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM tasks WHERE parent_id = ?1",
        [&input.parent_id],
        |row| row.get::<_, i64>(0),
    )? + 1;

    let row = TaskRow {
        id: id.clone(),
        title: title.clone(),
        description: String::new(),
        status: STATUS_TODO.into(),
        priority: 0,
        project_id: parent.project_id.clone(),
        start_at: None,
        due_at: None,
        completed_at: None,
        parent_id: Some(input.parent_id),
        sort_order: sort,
        created_at: ts.clone(),
        updated_at: ts,
        archived_at: None,
        deleted_at: None,
        recurrence_rule: None,
        reminder_minutes: None,
        reminder_fired_for_due: None,
    };
    repo::insert_task(conn, &row)?;
    search_repo::task_fts_upsert(conn, &id)?;
    Ok(SubtaskSummary {
        id,
        title,
        status: STATUS_TODO.into(),
        sort_order: sort,
        completed_at: None,
    })
}

pub fn update_subtask(conn: &Connection, input: UpdateSubtaskInput) -> AppResult<SubtaskSummary> {
    let mut row = repo::get_task(conn, &input.id)?.ok_or_else(|| AppError::not_found("subtask not found"))?;
    if row.parent_id.is_none() {
        return Err(AppError::validation("not a subtask"));
    }
    if let Some(title) = &input.title {
        row.title = normalize_title(title);
    }
    if let Some(status) = &input.status {
        let st = normalize_status(status)?;
        row.completed_at = completion_timestamp(&st, row.completed_at.as_deref());
        row.status = st;
    }
    if let Some(order) = input.sort_order {
        row.sort_order = order;
    }
    row.updated_at = repo::now_iso();
    repo::update_task_row(conn, &row)?;
    search_repo::task_fts_upsert(conn, &row.id)?;
    Ok(SubtaskSummary {
        id: row.id,
        title: row.title,
        status: row.status,
        sort_order: row.sort_order,
        completed_at: row.completed_at,
    })
}

pub fn reorder_tasks(conn: &Connection, input: ReorderTasksInput) -> AppResult<()> {
    let status = normalize_status(&input.status)?;
    if input.ordered_ids.is_empty() {
        return Ok(());
    }
    repo::with_tx(conn, |conn| {
        let ts = repo::now_iso();
        for (index, id) in input.ordered_ids.iter().enumerate() {
            let Some(mut row) = repo::get_task(conn, id)? else {
                continue;
            };
            if row.deleted_at.is_some() {
                continue;
            }
            row.sort_order = index as i64;
            let moving_to_done = status == STATUS_DONE && row.status != STATUS_DONE;
            if moving_to_done {
                row.status = STATUS_DONE.into();
                row.completed_at = completion_timestamp(STATUS_DONE, row.completed_at.as_deref());
                if !apply_completion(conn, &mut row)? {
                    row.sort_order = index as i64;
                    row.updated_at = ts.clone();
                    repo::update_task_row(conn, &row)?;
                    search_repo::task_fts_upsert(conn, id)?;
                    continue;
                }
            } else {
                row.status = status.clone();
                row.completed_at = completion_timestamp(&row.status, row.completed_at.as_deref());
            }
            row.updated_at = ts.clone();
            repo::update_task_row(conn, &row)?;
            search_repo::task_fts_upsert(conn, id)?;
        }
        Ok(())
    })
}

pub fn duplicate_task(conn: &Connection, id: &str) -> AppResult<TaskDetail> {
    let detail = get_task(conn, id)?;
    let ts = repo::now_iso();
    let new_title = format!("{} (copy)", detail.task.title);
    let created = create_task(
        conn,
        CreateTaskInput {
            title: new_title,
            description: Some(detail.description),
            status: Some(detail.task.status),
            priority: Some(detail.task.priority),
            project_id: detail.task.project_id.clone(),
            start_at: detail.task.start_at.clone(),
            due_at: detail.task.due_at.clone(),
            parent_id: None,
            recurrence_rule: detail.task.recurrence_rule.clone(),
            reminder_minutes: detail.task.reminder_minutes,
            tag_ids: detail.task.tags.iter().map(|t| t.id.clone()).collect(),
        },
    )?;
    for sub in detail.subtasks {
        create_subtask(
            conn,
            CreateSubtaskInput {
                parent_id: created.task.id.clone(),
                title: sub.title,
            },
        )?;
    }
    let _ = ts;
    get_task(conn, &created.task.id)
}

pub fn trash_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_deleted(conn, id, Some(&repo::now_iso()))?;
    search_repo::task_fts_delete(conn, id)
}

pub fn restore_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_deleted(conn, id, None)?;
    search_repo::task_fts_upsert(conn, id)
}

pub fn archive_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_archived(conn, id, Some(&repo::now_iso()))?;
    search_repo::task_fts_upsert(conn, id)
}

pub fn unarchive_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_archived(conn, id, None)?;
    search_repo::task_fts_upsert(conn, id)
}

pub fn purge_task(conn: &Connection, id: &str) -> AppResult<()> {
    let row = repo::get_task(conn, id)?.ok_or_else(|| AppError::not_found("task not found"))?;
    if row.deleted_at.is_none() {
        return Err(AppError::validation("task must be in trash before purge"));
    }
    repo::purge_task(conn, id)?;
    search_repo::task_fts_delete(conn, id)
}

pub fn set_task_tags(conn: &Connection, input: SetTaskTagsInput) -> AppResult<TaskDetail> {
    repo::get_task(conn, &input.task_id)?.ok_or_else(|| AppError::not_found("task not found"))?;
    repo::with_tx(conn, |conn| {
        repo::clear_task_tags(conn, &input.task_id)?;
        for tag_id in &input.tag_ids {
            notes_repo::get_tag(conn, tag_id)?.ok_or_else(|| AppError::not_found("tag not found"))?;
            repo::link_task_tag(conn, &input.task_id, tag_id)?;
        }
        Ok(())
    })?;
    get_task(conn, &input.task_id)
}

pub fn link_task_note(conn: &Connection, input: LinkTaskNoteInput) -> AppResult<TaskDetail> {
    repo::get_task(conn, &input.task_id)?.ok_or_else(|| AppError::not_found("task not found"))?;
    if !repo::note_exists_active(conn, &input.note_id)? {
        return Err(AppError::not_found("note not found"));
    }
    repo::link_note(conn, &input.task_id, &input.note_id, &repo::now_iso())?;
    get_task(conn, &input.task_id)
}

pub fn unlink_task_note(conn: &Connection, task_id: &str, note_id: &str) -> AppResult<TaskDetail> {
    repo::unlink_note(conn, task_id, note_id)?;
    get_task(conn, task_id)
}

pub fn create_note_for_task(
    conn: &Connection,
    paths: &WorkspacePaths,
    task_id: &str,
) -> AppResult<TaskDetail> {
    let detail = get_task(conn, task_id)?;
    let body = if detail.description.trim().is_empty() {
        format!("# {}\n\n_Linked from task._\n", detail.task.title)
    } else {
        format!("# {}\n\n{}\n", detail.task.title, detail.description)
    };
    let note = notes_service::create_note(
        conn,
        paths,
        CreateNoteInput {
            title: Some(detail.task.title.clone()),
            body: Some(body),
            folder_id: None,
            tag_ids: vec![],
        },
    )?;
    repo::link_note(conn, task_id, &note.note.id, &repo::now_iso())?;
    get_task(conn, task_id)
}

pub fn poll_task_reminders(
    conn: &Connection,
    input: PollTaskRemindersInput,
) -> AppResult<Vec<TaskReminderNotice>> {
    let now = parse_poll_now(&input.now_iso)?;
    let mut notices = Vec::new();
    for row in repo::list_reminder_candidates(conn)? {
        let Some(due_at) = row.due_at.clone() else {
            continue;
        };
        let Some(mins) = row.reminder_minutes else {
            continue;
        };
        if row.reminder_fired_for_due.as_deref() == Some(due_at.as_str()) {
            continue;
        }
        let Ok(fire_at) = reminder_fire_at(&due_at, mins) else {
            continue;
        };
        if now >= fire_at {
            repo::set_reminder_fired(conn, &row.id, &due_at)?;
            notices.push(TaskReminderNotice {
                id: row.id,
                title: row.title,
                due_at,
            });
        }
    }
    Ok(notices)
}

// ---------------------------------------------------------------------------
// Dashboard
// ---------------------------------------------------------------------------

pub fn dashboard_stats(conn: &Connection, client_local_date: &str) -> AppResult<DashboardTaskStats> {
    let today = list_tasks(
        conn,
        ListTasksInput {
            view: TaskView::Today,
            client_local_date: Some(client_local_date.into()),
            sort: TaskSort::Due,
            ..Default::default()
        },
    )?;
    let overdue = list_tasks(
        conn,
        ListTasksInput {
            view: TaskView::Overdue,
            client_local_date: Some(client_local_date.into()),
            sort: TaskSort::Due,
            ..Default::default()
        },
    )?;
    let upcoming = list_tasks(
        conn,
        ListTasksInput {
            view: TaskView::Upcoming,
            client_local_date: Some(client_local_date.into()),
            sort: TaskSort::Due,
            ..Default::default()
        },
    )?;

    let completed_today_count: i64 = conn.query_row(
        "SELECT COUNT(1) FROM tasks
         WHERE status = ?1 AND deleted_at IS NULL AND parent_id IS NULL
           AND completed_at IS NOT NULL AND date(completed_at) = date(?2)",
        params![STATUS_DONE, client_local_date],
        |row| row.get(0),
    )?;

    let projects = list_projects(conn, false)?;
    let mut project_progress = Vec::new();
    for project in projects {
        let total = project.active_task_count + project.done_task_count;
        let percent_done = if total == 0 {
            0
        } else {
            ((project.done_task_count as f64 / total as f64) * 100.0).round() as i32
        };
        project_progress.push(ProjectProgress {
            project,
            percent_done,
        });
    }

    Ok(DashboardTaskStats {
        today,
        overdue,
        upcoming,
        completed_today_count,
        project_progress,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::migrations::run_pending;

    fn fixture() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        run_pending(&conn).unwrap();
        conn
    }

    #[test]
    fn task_crud_and_inbox_filter() {
        let conn = fixture();
        let detail = create_task(
            &conn,
            CreateTaskInput {
                title: "Write docs".into(),
                description: Some("**markdown**".into()),
                status: Some(STATUS_TODO.into()),
                priority: Some(2),
                project_id: None,
                start_at: None,
                due_at: None,
                parent_id: None,
                recurrence_rule: None,
                reminder_minutes: None,
                tag_ids: vec![],
            },
        )
        .unwrap();
        assert_eq!(detail.task.title, "Write docs");

        let inbox = list_tasks(
            &conn,
            ListTasksInput {
                view: TaskView::Inbox,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(inbox.len(), 1);

        update_task(
            &conn,
            UpdateTaskInput {
                id: detail.task.id.clone(),
                title: "Write docs".into(),
                description: detail.description,
                status: STATUS_DONE.into(),
                priority: 2,
                project_id: None,
                start_at: None,
                due_at: None,
                recurrence_rule: None,
                reminder_minutes: None,
            },
        )
        .unwrap();
        let done = list_tasks(
            &conn,
            ListTasksInput {
                view: TaskView::Completed,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(done.len(), 1);
    }

    #[test]
    fn project_delete_moves_tasks_to_inbox() {
        let conn = fixture();
        let project = create_project(
            &conn,
            CreateProjectInput {
                name: "Home".into(),
                description: None,
                color: None,
                icon: None,
            },
        )
        .unwrap();
        let task = create_task(
            &conn,
            CreateTaskInput {
                title: "Chore".into(),
                description: None,
                status: None,
                priority: None,
                project_id: Some(project.id.clone()),
                start_at: None,
                due_at: None,
                parent_id: None,
                recurrence_rule: None,
                reminder_minutes: None,
                tag_ids: vec![],
            },
        )
        .unwrap();
        delete_project(
            &conn,
            DeleteProjectInput {
                id: project.id,
                move_tasks_to_inbox: true,
            },
        )
        .unwrap();
        let refreshed = get_task(&conn, &task.task.id).unwrap();
        assert!(refreshed.task.project_id.is_none());
    }

    #[test]
    fn reorder_changes_status_and_order() {
        let conn = fixture();
        let a = create_task(
            &conn,
            CreateTaskInput {
                title: "A".into(),
                description: None,
                status: Some(STATUS_TODO.into()),
                priority: None,
                project_id: None,
                start_at: None,
                due_at: None,
                parent_id: None,
                recurrence_rule: None,
                reminder_minutes: None,
                tag_ids: vec![],
            },
        )
        .unwrap();
        let b = create_task(
            &conn,
            CreateTaskInput {
                title: "B".into(),
                description: None,
                status: Some(STATUS_TODO.into()),
                priority: None,
                project_id: None,
                start_at: None,
                due_at: None,
                parent_id: None,
                recurrence_rule: None,
                reminder_minutes: None,
                tag_ids: vec![],
            },
        )
        .unwrap();

        reorder_tasks(
            &conn,
            ReorderTasksInput {
                status: STATUS_IN_PROGRESS.into(),
                ordered_ids: vec![b.task.id.clone(), a.task.id.clone()],
            },
        )
        .unwrap();

        let b_row = repo::get_task(&conn, &b.task.id).unwrap().unwrap();
        assert_eq!(b_row.status, STATUS_IN_PROGRESS);
        assert_eq!(b_row.sort_order, 0);
    }

    #[test]
    fn recurring_task_rolls_due_on_complete() {
        let conn = fixture();
        let rule = r#"{"freq":"daily","interval":1,"byWeekday":[]}"#;
        let detail = create_task(
            &conn,
            CreateTaskInput {
                title: "Daily".into(),
                description: None,
                status: Some(STATUS_TODO.into()),
                priority: None,
                project_id: None,
                start_at: None,
                due_at: Some("2026-01-01".into()),
                parent_id: None,
                recurrence_rule: Some(rule.into()),
                reminder_minutes: None,
                tag_ids: vec![],
            },
        )
        .unwrap();

        update_task(
            &conn,
            UpdateTaskInput {
                id: detail.task.id.clone(),
                title: detail.task.title,
                description: String::new(),
                status: STATUS_DONE.into(),
                priority: 0,
                project_id: None,
                start_at: None,
                due_at: Some("2026-01-01".into()),
                recurrence_rule: Some(rule.into()),
                reminder_minutes: None,
            },
        )
        .unwrap();

        let row = repo::get_task(&conn, &detail.task.id).unwrap().unwrap();
        assert_eq!(row.status, STATUS_TODO);
        assert_eq!(row.due_at.as_deref(), Some("2026-01-02"));
        assert!(row.completed_at.is_none());
    }
}