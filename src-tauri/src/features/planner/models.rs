use serde::{Deserialize, Serialize};

use crate::features::calendar::models::CalendarOccurrence;
use crate::features::journal::models::JournalEntrySummary;
use crate::features::tasks::models::TaskSummary;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayWorkspaceInput {
    pub local_date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayWorkspaceSnapshot {
    pub local_date: String,
    pub events: Vec<CalendarOccurrence>,
    pub tasks_today: Vec<TaskSummary>,
    pub overdue_tasks: Vec<TaskSummary>,
    pub journal: Option<JournalEntrySummary>,
    pub completed_today_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Habit {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
    pub archived_at: Option<String>,
    pub completed_today: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHabitInput {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateHabitInput {
    pub id: String,
    pub name: Option<String>,
    pub color: Option<String>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToggleHabitLogInput {
    pub habit_id: String,
    pub log_date: String,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoodEntry {
    pub entry_date: String,
    pub mood: i64,
    pub note: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetMoodInput {
    pub entry_date: String,
    pub mood: i64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityTimelineItem {
    pub id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub title: String,
    pub action: String,
    pub occurred_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityTimelineInput {
    #[serde(default = "default_timeline_limit")]
    pub limit: i64,
}

fn default_timeline_limit() -> i64 {
    40
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateReviewJournalInput {
    /// `weekly` or `monthly`
    pub kind: String,
    pub entry_date: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardPlannerStats {
    pub habits_total: i64,
    pub habits_done_today: i64,
    pub mood_today: Option<MoodEntry>,
    pub events_next_seven_days: i64,
    pub recent_activity: Vec<ActivityTimelineItem>,
}