use tauri::State;

use crate::core::error::CommandError;
use crate::features::tasks::models::*;
use crate::features::tasks::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn projects_list(
    state: State<'_, AppState>,
    include_archived: Option<bool>,
) -> Result<Vec<ProjectSummary>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::list_projects(conn, include_archived.unwrap_or(false)))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn projects_create(
    state: State<'_, AppState>,
    input: CreateProjectInput,
) -> Result<ProjectSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_project(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn projects_update(
    state: State<'_, AppState>,
    input: UpdateProjectInput,
) -> Result<ProjectSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_project(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn projects_archive(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::archive_project(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn projects_restore(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::restore_project(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn projects_delete(
    state: State<'_, AppState>,
    input: DeleteProjectInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_project(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_list(
    state: State<'_, AppState>,
    input: Option<ListTasksInput>,
) -> Result<Vec<TaskSummary>, CommandError> {
    let input = input.unwrap_or_default();
    state
        .workspace
        .database
        .with_conn(|conn| service::list_tasks(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_get(state: State<'_, AppState>, id: String) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::get_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_create(
    state: State<'_, AppState>,
    input: CreateTaskInput,
) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_update(
    state: State<'_, AppState>,
    input: UpdateTaskInput,
) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_create_subtask(
    state: State<'_, AppState>,
    input: CreateSubtaskInput,
) -> Result<SubtaskSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_subtask(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_update_subtask(
    state: State<'_, AppState>,
    input: UpdateSubtaskInput,
) -> Result<SubtaskSummary, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_subtask(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_reorder(
    state: State<'_, AppState>,
    input: ReorderTasksInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::reorder_tasks(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_duplicate(
    state: State<'_, AppState>,
    id: String,
) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::duplicate_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_trash(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::trash_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_restore(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::restore_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_archive(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::archive_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_unarchive(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unarchive_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_purge(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::purge_task(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_set_tags(
    state: State<'_, AppState>,
    input: SetTaskTagsInput,
) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::set_task_tags(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_link_note(
    state: State<'_, AppState>,
    input: LinkTaskNoteInput,
) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::link_task_note(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_unlink_note(
    state: State<'_, AppState>,
    task_id: String,
    note_id: String,
) -> Result<TaskDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::unlink_task_note(conn, &task_id, &note_id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_create_note(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<TaskDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::create_note_for_task(conn, &ws.paths, &task_id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_list_for_note(
    state: State<'_, AppState>,
    note_id: String,
) -> Result<Vec<TaskSummary>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::list_tasks_for_note(conn, &note_id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn tasks_poll_reminders(
    state: State<'_, AppState>,
    input: PollTaskRemindersInput,
) -> Result<Vec<TaskReminderNotice>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::poll_task_reminders(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn dashboard_task_stats(
    state: State<'_, AppState>,
    client_local_date: String,
) -> Result<DashboardTaskStats, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::dashboard_stats(conn, &client_local_date))
        .map_err(CommandError::from)
}