use tauri::State;

use crate::core::error::CommandError;
use crate::features::journal::models::JournalEntryDetail;
use crate::features::planner::models::{
    ActivityTimelineInput, ActivityTimelineItem, CreateHabitInput, CreateReviewJournalInput,
    DashboardPlannerStats, Habit, MoodEntry, SetMoodInput, TodayWorkspaceInput,
    TodayWorkspaceSnapshot, ToggleHabitLogInput, UpdateHabitInput,
};
use crate::features::planner::service;
use crate::workspace::state::AppState;

#[tauri::command]
pub fn planner_today_snapshot(
    state: State<'_, AppState>,
    input: TodayWorkspaceInput,
) -> Result<TodayWorkspaceSnapshot, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::today_snapshot(conn, &state.workspace.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_habits_list(state: State<'_, AppState>, local_date: String) -> Result<Vec<Habit>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::list_habits(conn, &local_date))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_habits_create(
    state: State<'_, AppState>,
    input: CreateHabitInput,
) -> Result<Habit, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::create_habit(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_habits_update(
    state: State<'_, AppState>,
    input: UpdateHabitInput,
) -> Result<Habit, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::update_habit(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_habits_archive(state: State<'_, AppState>, id: String) -> Result<(), CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::archive_habit(conn, &id))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_habits_toggle_log(
    state: State<'_, AppState>,
    input: ToggleHabitLogInput,
) -> Result<Vec<Habit>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::toggle_habit_log(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_mood_set(state: State<'_, AppState>, input: SetMoodInput) -> Result<MoodEntry, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::set_mood(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_mood_get(
    state: State<'_, AppState>,
    entry_date: String,
) -> Result<Option<MoodEntry>, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::get_mood(conn, &entry_date))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_activity_timeline(
    state: State<'_, AppState>,
    input: Option<ActivityTimelineInput>,
) -> Result<Vec<ActivityTimelineItem>, CommandError> {
    let input = input.unwrap_or(ActivityTimelineInput { limit: 40 });
    state
        .workspace
        .database
        .with_conn(|conn| service::activity_timeline(conn, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn planner_create_review_journal(
    state: State<'_, AppState>,
    input: CreateReviewJournalInput,
) -> Result<JournalEntryDetail, CommandError> {
    let ws = &state.workspace;
    ws.database
        .with_conn(|conn| service::create_review_journal(conn, &ws.paths, input))
        .map_err(CommandError::from)
}

#[tauri::command]
pub fn dashboard_planner_stats(
    state: State<'_, AppState>,
    local_date: String,
) -> Result<DashboardPlannerStats, CommandError> {
    state
        .workspace
        .database
        .with_conn(|conn| service::dashboard_planner_stats(conn, &local_date))
        .map_err(CommandError::from)
}