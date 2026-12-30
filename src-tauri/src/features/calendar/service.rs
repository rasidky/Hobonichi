use chrono::Utc;
use rusqlite::Connection;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::features::calendar::ics;
use crate::features::calendar::models::{
    CalendarCategory, CalendarEventDetail, CalendarOccurrence, CalendarRangeResult, CreateEventInput,
    CreateTaskForDateInput, EventReminderNotice, ExportIcsInput, ExportIcsResult, IcsImportFailure,
    ImportIcsInput, ImportIcsResult, ListCalendarRangeInput, PollEventRemindersInput,
    RescheduleEventInput, RescheduleTaskFromCalendarInput, UpdateEventInput,
};
use crate::features::calendar::recurrence::expand_occurrence_starts;
use crate::features::calendar::repo::{self, EventRow};
use crate::features::search::repo as search_repo;
use crate::features::tasks::models::{CreateTaskInput, UpdateTaskInput};
use crate::features::tasks::service as task_service;

const STARTER_CATEGORIES: &[(&str, &str)] = &[
    ("Personal", "#BA8067"),
    ("Work", "#243129"),
    ("Focus", "#819477"),
];

pub fn ensure_starter_categories(conn: &Connection) -> AppResult<()> {
    if repo::count_categories(conn)? > 0 {
        return Ok(());
    }
    for (i, (name, color)) in STARTER_CATEGORIES.iter().enumerate() {
        repo::insert_category(conn, name, color, i as i64)?;
    }
    Ok(())
}

pub fn list_categories(conn: &Connection) -> AppResult<Vec<CalendarCategory>> {
    ensure_starter_categories(conn)?;
    repo::list_categories(conn)
}

pub fn create_category(conn: &Connection, name: &str, color: &str) -> AppResult<CalendarCategory> {
    let order = repo::count_categories(conn)?;
    repo::insert_category(conn, name, color, order)
}

pub fn update_category(
    conn: &Connection,
    id: &str,
    name: &str,
    color: &str,
) -> AppResult<CalendarCategory> {
    repo::update_category(conn, id, name, color)
}

pub fn delete_category(conn: &Connection, id: &str) -> AppResult<()> {
    repo::delete_category(conn, id)
}

fn validate_title(title: &str) -> AppResult<()> {
    if title.trim().is_empty() {
        return Err(AppError::validation("title is required"));
    }
    Ok(())
}

pub fn create_event(conn: &Connection, input: CreateEventInput) -> AppResult<CalendarEventDetail> {
    validate_title(&input.title)?;
    let now = Utc::now().to_rfc3339();
    let id = Uuid::new_v4().to_string();
    let row = EventRow {
        id: id.clone(),
        title: input.title.trim().to_string(),
        description: input.description.unwrap_or_default(),
        category_id: input.category_id,
        project_id: input.project_id,
        location: input.location.unwrap_or_default(),
        all_day: input.all_day,
        start_at: input.start_at,
        end_at: input.end_at,
        timezone: input.timezone.unwrap_or_default(),
        recurrence_rule: input.recurrence_rule,
        recurrence_parent_id: None,
        created_at: now.clone(),
        updated_at: now,
    };
    repo::insert_event(conn, &row)?;
    if let Some(mins) = input.reminder_minutes {
        repo::replace_reminders(conn, &id, &mins)?;
    }
    search_repo::calendar_event_fts_upsert(conn, &id)?;
    get_event(conn, &id)
}

pub fn get_event(conn: &Connection, id: &str) -> AppResult<CalendarEventDetail> {
    repo::get_event(conn, id)
}

pub fn update_event(conn: &Connection, input: UpdateEventInput) -> AppResult<CalendarEventDetail> {
    let mut row = repo::load_row(conn, &input.id)?;
    if let Some(t) = input.title {
        validate_title(&t)?;
        row.title = t.trim().to_string();
    }
    if let Some(d) = input.description {
        row.description = d;
    }
    if let Some(c) = input.category_id {
        row.category_id = Some(c);
    }
    if let Some(p) = input.project_id {
        row.project_id = Some(p);
    }
    if let Some(l) = input.location {
        row.location = l;
    }
    if let Some(a) = input.all_day {
        row.all_day = a;
    }
    if let Some(s) = input.start_at {
        row.start_at = s;
    }
    if let Some(e) = input.end_at {
        row.end_at = e;
    }
    if let Some(tz) = input.timezone {
        row.timezone = tz;
    }
    if let Some(r) = input.recurrence_rule {
        row.recurrence_rule = Some(r);
    }
    row.updated_at = Utc::now().to_rfc3339();
    repo::update_event_row(conn, &row)?;
    if let Some(mins) = input.reminder_minutes {
        repo::replace_reminders(conn, &input.id, &mins)?;
    }
    search_repo::calendar_event_fts_upsert(conn, &input.id)?;
    get_event(conn, &input.id)
}

pub fn delete_event(conn: &Connection, id: &str) -> AppResult<()> {
    repo::delete_event(conn, id)?;
    search_repo::calendar_event_fts_delete(conn, id)
}

pub fn duplicate_event(conn: &Connection, id: &str) -> AppResult<CalendarEventDetail> {
    let detail = get_event(conn, id)?;
    create_event(
        conn,
        CreateEventInput {
            title: format!("{} (copy)", detail.event.title),
            description: Some(detail.description),
            category_id: detail.event.category_id,
            project_id: detail.event.project_id,
            location: Some(detail.event.location),
            all_day: detail.event.all_day,
            start_at: detail.event.start_at,
            end_at: detail.event.end_at,
            timezone: Some(detail.event.timezone),
            recurrence_rule: None,
            reminder_minutes: Some(detail.reminders.iter().map(|r| r.minutes_before).collect()),
        },
    )
}

pub fn reschedule_event(conn: &Connection, input: RescheduleEventInput) -> AppResult<CalendarEventDetail> {
    update_event(
        conn,
        UpdateEventInput {
            id: input.event_id,
            title: None,
            description: None,
            category_id: None,
            project_id: None,
            location: None,
            all_day: Some(input.all_day),
            start_at: Some(input.start_at),
            end_at: Some(input.end_at),
            timezone: None,
            recurrence_rule: None,
            reminder_minutes: None,
        },
    )
}

pub fn list_range(
    conn: &Connection,
    input: ListCalendarRangeInput,
    include_completed_tasks: bool,
) -> AppResult<CalendarRangeResult> {
    let rows = repo::list_events_in_range(conn, &input.range_start, &input.range_end)?;
    let mut events = Vec::new();
    for row in rows {
        let color = row
            .category_id
            .as_deref()
            .and_then(|id| repo::category_color(conn, id).ok().flatten());
        if let Some(rule) = &row.recurrence_rule {
            let instances = expand_occurrence_starts(
                row.all_day,
                &row.start_at,
                &row.end_at,
                rule,
                &input.range_start,
                &input.range_end,
                500,
            )?;
            for (start, end) in instances {
                let occ_id = format!("{}::{}", row.id, start);
                events.push(CalendarOccurrence {
                    occurrence_id: occ_id,
                    event_id: row.id.clone(),
                    title: row.title.clone(),
                    category_id: row.category_id.clone(),
                    category_color: color.clone(),
                    project_id: row.project_id.clone(),
                    all_day: row.all_day,
                    start_at: start,
                    end_at: end,
                    timezone: row.timezone.clone(),
                    location: row.location.clone(),
                    is_recurring_instance: true,
                });
            }
        } else {
            events.push(CalendarOccurrence {
                occurrence_id: row.id.clone(),
                event_id: row.id.clone(),
                title: row.title.clone(),
                category_id: row.category_id.clone(),
                category_color: color,
                project_id: row.project_id.clone(),
                all_day: row.all_day,
                start_at: row.start_at.clone(),
                end_at: row.end_at.clone(),
                timezone: row.timezone.clone(),
                location: row.location.clone(),
                is_recurring_instance: false,
            });
        }
    }
    events.sort_by(|a, b| a.start_at.cmp(&b.start_at));
    let tasks = repo::list_tasks_for_calendar(
        conn,
        &input.range_start,
        &input.range_end,
        include_completed_tasks,
    )?;
    Ok(CalendarRangeResult { events, tasks })
}

pub fn reschedule_task(conn: &Connection, input: RescheduleTaskFromCalendarInput) -> AppResult<()> {
    let detail = task_service::get_task(conn, &input.task_id)?;
    let t = detail.task;
    task_service::update_task(
        conn,
        UpdateTaskInput {
            id: input.task_id,
            title: t.title,
            description: detail.description,
            status: t.status,
            priority: t.priority,
            project_id: t.project_id,
            start_at: input.start_at.or(t.start_at),
            due_at: input.due_at.or(t.due_at),
        },
    )?;
    Ok(())
}

pub fn create_task_for_date(conn: &Connection, input: CreateTaskForDateInput) -> AppResult<()> {
    validate_title(&input.title)?;
    task_service::create_task(
        conn,
        CreateTaskInput {
            title: input.title,
            description: None,
            status: None,
            priority: None,
            project_id: input.project_id,
            start_at: None,
            due_at: Some(input.date),
            parent_id: None,
            tag_ids: vec![],
        },
    )?;
    Ok(())
}

pub fn import_ics_file(conn: &Connection, input: ImportIcsInput) -> AppResult<ImportIcsResult> {
    let path = std::path::Path::new(&input.path);
    if !path.is_absolute() {
        return Err(AppError::validation("ICS path must be absolute"));
    }
    let parsed = ics::read_ics_file(path)?;
    let mut imported = 0usize;
    let mut failed = Vec::new();
    for ev in parsed {
        let title = ev.title.clone();
        match create_event(conn, ics::to_create_input(&ev)) {
            Ok(_) => imported += 1,
            Err(err) => failed.push(IcsImportFailure {
                title,
                message: err.to_string(),
            }),
        }
    }
    Ok(ImportIcsResult { imported, failed })
}

pub fn export_ics_range(conn: &Connection, input: ExportIcsInput) -> AppResult<ExportIcsResult> {
    let rows = repo::list_events_in_range(conn, &input.range_start, &input.range_end)?;
    let mut tuples = Vec::new();
    for row in rows {
        if row.recurrence_rule.is_some() {
            continue;
        }
        tuples.push((
            row.id.clone(),
            row.title.clone(),
            row.description.clone(),
            row.start_at.clone(),
            row.all_day,
            row.end_at.clone(),
        ));
    }
    let body = ics::export_events_ics("MyHobonichi", &tuples);
    let dest = std::path::Path::new(&input.destination_path);
    crate::features::notes::fs::write_atomic(dest, &body)?;
    Ok(ExportIcsResult {
        exported: tuples.len(),
        path: input.destination_path,
    })
}

pub fn poll_event_reminders(
    conn: &Connection,
    input: PollEventRemindersInput,
) -> AppResult<Vec<EventReminderNotice>> {
    use chrono::{DateTime, Duration, NaiveDateTime, Utc};

    let now = DateTime::parse_from_rfc3339(&input.client_now_iso)
        .map(|d| d.with_timezone(&Utc))
        .or_else(|_| {
            NaiveDateTime::parse_from_str(&input.client_now_iso, "%Y-%m-%dT%H:%M:%S").map(|n| {
                DateTime::<Utc>::from_naive_utc_and_offset(n, Utc)
            })
        })
        .map_err(|_| AppError::validation("client_now_iso is invalid"))?;

    let range = list_range(
        conn,
        ListCalendarRangeInput {
            range_start: input.local_date.clone(),
            range_end: input.local_date,
        },
        false,
    )?;

    let mut notices = Vec::new();
    for occ in range.events {
        let reminders = repo::list_reminders(conn, &occ.event_id)?;
        if reminders.is_empty() {
            continue;
        }
        let start = parse_occurrence_start(&occ.start_at, occ.all_day)?;
        for rem in reminders {
            if crate::features::planner::repo::reminder_already_fired(
                conn,
                &occ.event_id,
                &occ.start_at,
                rem.minutes_before,
            )? {
                continue;
            }
            let fire_at = start - Duration::minutes(rem.minutes_before);
            if now >= fire_at {
                crate::features::planner::repo::record_reminder_fired(
                    conn,
                    &occ.event_id,
                    &occ.start_at,
                    rem.minutes_before,
                )?;
                notices.push(EventReminderNotice {
                    event_id: occ.event_id.clone(),
                    title: occ.title.clone(),
                    start_at: occ.start_at.clone(),
                });
            }
        }
    }
    Ok(notices)
}

fn parse_occurrence_start(raw: &str, all_day: bool) -> AppResult<chrono::DateTime<Utc>> {
    use chrono::{NaiveDate, NaiveDateTime, TimeZone, Utc};
    if all_day || raw.len() <= 10 {
        let d = NaiveDate::parse_from_str(&raw[0..10], "%Y-%m-%d")
            .map_err(|_| AppError::validation("invalid event date"))?;
        return Ok(Utc.from_utc_datetime(&d.and_hms_opt(0, 0, 0).unwrap()));
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(dt.with_timezone(&Utc));
    }
    let nd = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S")
        .map_err(|_| AppError::validation("invalid event datetime"))?;
    Ok(Utc.from_utc_datetime(&nd))
}

// expose load_row for service update
pub mod repo_helpers {
    pub use super::repo::load_row as load_event_row;
}