use rusqlite::Connection;

use crate::core::error::AppResult;
use crate::core::paths::WorkspacePaths;
use crate::features::calendar::models::ListCalendarRangeInput;
use crate::features::calendar::service as calendar_service;
use crate::features::journal::models::{GetJournalByDateInput, ListJournalInput};
use crate::features::journal::service as journal_service;
use crate::features::journal::models::{ApplyTemplateInput, GetJournalByDateInput, JournalEntryDetail};
use crate::features::planner::models::{
    ActivityTimelineInput, ActivityTimelineItem, CreateHabitInput, CreateReviewJournalInput,
    DashboardPlannerStats, SetMoodInput, TodayWorkspaceInput, TodayWorkspaceSnapshot,
    ToggleHabitLogInput, UpdateHabitInput, Habit, MoodEntry,
};
use crate::features::planner::repo;
use crate::features::tasks::models::{ListTasksInput, TaskView};
use crate::features::tasks::service as task_service;

pub fn today_snapshot(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: TodayWorkspaceInput,
) -> AppResult<TodayWorkspaceSnapshot> {
    let date = input.local_date.clone();
    let range = calendar_service::list_range(
        conn,
        ListCalendarRangeInput {
            range_start: date.clone(),
            range_end: date.clone(),
        },
        false,
    )?;
    let today_tasks = task_service::list_tasks(
        conn,
        ListTasksInput {
            view: TaskView::Today,
            project_id: None,
            tag_id: None,
            query: None,
            sort: Default::default(),
            client_local_date: Some(date.clone()),
            status: None,
        },
    )?;
    let overdue = task_service::list_tasks(
        conn,
        ListTasksInput {
            view: TaskView::Overdue,
            project_id: None,
            tag_id: None,
            query: None,
            sort: Default::default(),
            client_local_date: Some(date.clone()),
            status: None,
        },
    )?;
    let stats = task_service::dashboard_stats(conn, &date)?;
    let journal_list = journal_service::list_entries(
        conn,
        ListJournalInput {
            from_date: Some(date.clone()),
            to_date: Some(date.clone()),
            favorites_only: false,
        },
    )?;
    let journal = journal_list.into_iter().next();
    if journal.is_none() {
        let _ = journal_service::get_or_create_for_date(
            conn,
            paths,
            GetJournalByDateInput {
                entry_date: date.clone(),
            },
        );
    }
    let journal = journal_service::list_entries(
        conn,
        ListJournalInput {
            from_date: Some(date.clone()),
            to_date: Some(date),
            favorites_only: false,
        },
    )?
    .into_iter()
    .next();

    Ok(TodayWorkspaceSnapshot {
        local_date: input.local_date,
        events: range.events,
        tasks_today: today_tasks,
        overdue_tasks: overdue,
        journal,
        completed_today_count: stats.completed_today_count,
    })
}

pub fn list_habits(conn: &Connection, local_date: &str) -> AppResult<Vec<Habit>> {
    repo::list_habits(conn, local_date)
}

pub fn create_habit(conn: &Connection, input: CreateHabitInput) -> AppResult<Habit> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err(crate::core::error::AppError::validation("habit name is required"));
    }
    let color = input.color.as_deref().unwrap_or("#819477");
    repo::insert_habit(conn, name, color)
}

pub fn update_habit(conn: &Connection, input: UpdateHabitInput) -> AppResult<Habit> {
    repo::update_habit(
        conn,
        &input.id,
        input.name.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty()),
        input.color.as_deref(),
        input.sort_order,
    )
}

pub fn archive_habit(conn: &Connection, id: &str) -> AppResult<()> {
    repo::archive_habit(conn, id)
}

pub fn toggle_habit_log(conn: &Connection, input: ToggleHabitLogInput) -> AppResult<Vec<Habit>> {
    repo::set_habit_log(conn, &input.habit_id, &input.log_date, input.completed)?;
    repo::list_habits(conn, &input.log_date)
}

pub fn set_mood(conn: &Connection, input: SetMoodInput) -> AppResult<MoodEntry> {
    if !(1..=5).contains(&input.mood) {
        return Err(crate::core::error::AppError::validation("mood must be between 1 and 5"));
    }
    repo::set_mood(
        conn,
        &input.entry_date,
        input.mood,
        input.note.as_deref().unwrap_or_default(),
    )
}

pub fn get_mood(conn: &Connection, entry_date: &str) -> AppResult<Option<MoodEntry>> {
    repo::get_mood(conn, entry_date)
}

pub fn activity_timeline(
    conn: &Connection,
    input: ActivityTimelineInput,
) -> AppResult<Vec<ActivityTimelineItem>> {
    repo::activity_timeline(conn, input.limit)
}

pub fn create_review_journal(
    conn: &Connection,
    paths: &WorkspacePaths,
    input: CreateReviewJournalInput,
) -> AppResult<JournalEntryDetail> {
    let kind = input.kind.to_ascii_lowercase();
    let template_name = match kind.as_str() {
        "weekly" => "Weekly Review",
        "monthly" => "Monthly Review",
        _ => return Err(crate::core::error::AppError::validation("kind must be weekly or monthly")),
    };
    journal_service::ensure_starter_templates(conn)?;
    let templates = journal_service::list_templates(conn)?;
    let tpl = templates
        .into_iter()
        .find(|t| t.name.eq_ignore_ascii_case(template_name))
        .ok_or_else(|| crate::core::error::AppError::not_found("review template not found"))?;
    let detail = journal_service::get_or_create_for_date(
        conn,
        paths,
        GetJournalByDateInput {
            entry_date: input.entry_date.clone(),
        },
    )?;
    let append = !detail.body.trim().is_empty();
    journal_service::apply_template(
        conn,
        paths,
        ApplyTemplateInput {
            entry_id: detail.entry.id,
            template_id: tpl.id,
            append,
        },
    )
}

pub fn dashboard_planner_stats(
    conn: &Connection,
    local_date: &str,
) -> AppResult<DashboardPlannerStats> {
    let habits_total = repo::count_active_habits(conn)?;
    let habits_done_today = repo::count_habits_done_on(conn, local_date)?;
    let mood_today = repo::get_mood(conn, local_date)?;
    let end = add_days_str(local_date, 7)?;
    let events = calendar_service::list_range(
        conn,
        ListCalendarRangeInput {
            range_start: local_date.to_string(),
            range_end: end,
        },
        false,
    )?;
    let recent_activity = repo::activity_timeline(conn, 5)?;
    Ok(DashboardPlannerStats {
        habits_total,
        habits_done_today,
        mood_today,
        events_next_seven_days: events.events.len() as i64,
        recent_activity,
    })
}

fn add_days_str(date: &str, days: i64) -> AppResult<String> {
    use chrono::NaiveDate;
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| crate::core::error::AppError::validation("invalid date"))?;
    Ok(d.checked_add_signed(chrono::Duration::days(days))
        .ok_or_else(|| crate::core::error::AppError::validation("date overflow"))?
        .format("%Y-%m-%d")
        .to_string())
}