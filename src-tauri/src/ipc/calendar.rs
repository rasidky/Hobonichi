use tauri::State;

use crate::core::error::CommandError;
use crate::features::calendar::models::{
    CalendarCategory, CalendarEventDetail, CalendarRangeResult, CreateEventInput,
    CreateTaskForDateInput, EventReminderNotice, ExportIcsInput, ExportIcsResult, ImportIcsInput,
    ImportIcsResult, ListCalendarRangeInput, PollEventRemindersInput, RescheduleEventInput,
    RescheduleTaskFromCalendarInput, UpdateEventInput,
};
use crate::features::calendar::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn calendar_categories_list(state: State<'_, AppState>) -> Result<Vec<CalendarCategory>, CommandError> {
    state
        .workspace
        .database
        .with_conn(service::list_categories)
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_categories_create(
    state: State<'_, AppState>,
    name: String,
    color: String,
) -> Result<CalendarCategory, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_category(conn, &name, &color))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_categories_update(
    state: State<'_, AppState>,
    id: String,
    name: String,
    color: String,
) -> Result<CalendarCategory, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_category(conn, &id, &name, &color))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_categories_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_category(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_list_range(
    state: State<'_, AppState>,
    input: ListCalendarRangeInput,
    include_completed_tasks: Option<bool>,
) -> Result<CalendarRangeResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| {
            service::list_range(conn, input, include_completed_tasks.unwrap_or(false))
        })
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<CalendarEventDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::get_event(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_create(
    state: State<'_, AppState>,
    input: CreateEventInput,
) -> Result<CalendarEventDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_event(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_update(
    state: State<'_, AppState>,
    input: UpdateEventInput,
) -> Result<CalendarEventDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_event(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_delete(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::delete_event(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_duplicate(
    state: State<'_, AppState>,
    id: String,
) -> Result<CalendarEventDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::duplicate_event(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_events_reschedule(
    state: State<'_, AppState>,
    input: RescheduleEventInput,
) -> Result<CalendarEventDetail, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::reschedule_event(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_tasks_reschedule(
    state: State<'_, AppState>,
    input: RescheduleTaskFromCalendarInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::reschedule_task(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_tasks_create_for_date(
    state: State<'_, AppState>,
    input: CreateTaskForDateInput,
) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_task_for_date(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_import_ics(
    state: State<'_, AppState>,
    input: ImportIcsInput,
) -> Result<ImportIcsResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::import_ics_file(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_export_ics(
    state: State<'_, AppState>,
    input: ExportIcsInput,
) -> Result<ExportIcsResult, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::export_ics_range(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn calendar_poll_reminders(
    state: State<'_, AppState>,
    input: PollEventRemindersInput,
) -> Result<Vec<EventReminderNotice>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::poll_event_reminders(conn, input))
        .map_err(CommandError::from)
}