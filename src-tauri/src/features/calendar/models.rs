use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarCategory {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventReminder {
    pub id: String,
    pub minutes_before: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventSummary {
    pub id: String,
    pub title: String,
    pub category_id: Option<String>,
    pub project_id: Option<String>,
    pub all_day: bool,
    pub start_at: String,
    pub end_at: String,
    pub timezone: String,
    pub location: String,
    pub has_recurrence: bool,
}

/// Expanded occurrence shown on the calendar grid (includes virtual IDs for recurring instances).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarOccurrence {
    pub occurrence_id: String,
    pub event_id: String,
    pub title: String,
    pub category_id: Option<String>,
    pub category_color: Option<String>,
    pub project_id: Option<String>,
    pub all_day: bool,
    pub start_at: String,
    pub end_at: String,
    pub timezone: String,
    pub location: String,
    pub is_recurring_instance: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventDetail {
    pub event: CalendarEventSummary,
    pub description: String,
    pub recurrence_rule: Option<String>,
    pub recurrence_parent_id: Option<String>,
    pub reminders: Vec<EventReminder>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListCalendarRangeInput {
    pub range_start: String,
    pub range_end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventInput {
    pub title: String,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub project_id: Option<String>,
    pub location: Option<String>,
    pub all_day: bool,
    pub start_at: String,
    pub end_at: String,
    pub timezone: Option<String>,
    pub recurrence_rule: Option<String>,
    pub reminder_minutes: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventInput {
    pub id: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub category_id: Option<String>,
    pub project_id: Option<String>,
    pub location: Option<String>,
    pub all_day: Option<bool>,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
    pub timezone: Option<String>,
    pub recurrence_rule: Option<String>,
    pub reminder_minutes: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RescheduleEventInput {
    pub occurrence_id: String,
    pub event_id: String,
    pub all_day: bool,
    pub start_at: String,
    pub end_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarTaskOccurrence {
    pub task_id: String,
    pub title: String,
    pub kind: String,
    pub at: String,
    pub all_day: bool,
    pub status: String,
    pub priority: String,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarRangeResult {
    pub events: Vec<CalendarOccurrence>,
    pub tasks: Vec<CalendarTaskOccurrence>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RescheduleTaskFromCalendarInput {
    pub task_id: String,
    pub due_at: Option<String>,
    pub start_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskForDateInput {
    pub title: String,
    pub date: String,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventReminderNotice {
    pub event_id: String,
    pub title: String,
    pub start_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PollEventRemindersInput {
    pub client_now_iso: String,
    pub local_date: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportIcsInput {
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportIcsResult {
    pub imported: usize,
    pub failed: Vec<IcsImportFailure>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IcsImportFailure {
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportIcsInput {
    pub range_start: String,
    pub range_end: String,
    pub destination_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportIcsResult {
    pub exported: usize,
    pub path: String,
}