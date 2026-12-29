use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::WorkspacePaths;
use crate::features::notes::models::CreateNoteInput;
use crate::features::notes::repo as notes_repo;
use crate::features::notes::service as notes_service;
use crate::features::tasks::models::*;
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
    repo::soft_delete_project(conn, &input.id)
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
    };

    repo::with_tx(conn, |conn| {
        repo::insert_task(conn, &row)?;
        for tag_id in &input.tag_ids {
            notes_repo::get_tag(conn, tag_id)?.ok_or_else(|| AppError::not_found("tag not found"))?;
            repo::link_task_tag(conn, &id, tag_id)?;
        }
        Ok(())
    })?;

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

    row.title = normalize_title(&input.title);
    row.description = input.description;
    row.status = status.clone();
    row.priority = normalize_priority(input.priority)?;
    row.project_id = input.project_id;
    row.start_at = input.start_at;
    row.due_at = input.due_at;
    row.completed_at = completion_timestamp(&status, row.completed_at.as_deref());
    row.updated_at = repo::now_iso();

    repo::update_task_row(conn, &row)?;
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
    };
    repo::insert_task(conn, &row)?;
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
    repo::with_tx(conn, |conn| repo::reorder_in_status(conn, &status, &input.ordered_ids))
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
    repo::set_task_deleted(conn, id, Some(&repo::now_iso()))
}

pub fn restore_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_deleted(conn, id, None)
}

pub fn archive_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_archived(conn, id, Some(&repo::now_iso()))
}

pub fn unarchive_task(conn: &Connection, id: &str) -> AppResult<()> {
    repo::set_task_archived(conn, id, None)
}

pub fn purge_task(conn: &Connection, id: &str) -> AppResult<()> {
    let row = repo::get_task(conn, id)?.ok_or_else(|| AppError::not_found("task not found"))?;
    if row.deleted_at.is_none() {
        return Err(AppError::validation("task must be in trash before purge"));
    }
    repo::purge_task(conn, id)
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
}