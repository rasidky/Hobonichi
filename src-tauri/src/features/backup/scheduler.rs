use chrono::{DateTime, Datelike, Duration, Local, Utc};

use crate::features::backup::models::BackupSchedule;

/// Returns true when a scheduled backup should run now.
pub fn schedule_due(schedule: &BackupSchedule, now_local: DateTime<Local>) -> bool {
    if !schedule.enabled {
        return false;
    }
    match schedule.frequency.as_str() {
        "interval" => {
            let Some(hours) = schedule.interval_hours else {
                return false;
            };
            let Some(last) = &schedule.last_success_at else {
                return true;
            };
            let Ok(last_dt) = DateTime::parse_from_rfc3339(last) else {
                return true;
            };
            let elapsed = Utc::now().signed_duration_since(last_dt.with_timezone(&Utc));
            elapsed >= Duration::hours(hours as i64)
        }
        "weekdays" => {
            let wd = now_local.weekday().num_days_from_monday() as u8;
            if !schedule.weekdays.contains(&wd) {
                return false;
            }
            !already_ran_today(schedule, now_local)
        }
        "weekly" => {
            if now_local.weekday().num_days_from_monday() != 0 {
                return false;
            }
            !already_ran_today(schedule, now_local)
        }
        "monthly" => {
            let dom = schedule.day_of_month.unwrap_or(1);
            if now_local.day() != dom {
                return false;
            }
            !already_ran_today(schedule, now_local)
        }
        _ => !already_ran_today(schedule, now_local),
    }
}

fn already_ran_today(schedule: &BackupSchedule, now_local: DateTime<Local>) -> bool {
    let Some(last) = &schedule.last_run_at else {
        return false;
    };
    let Ok(last_dt) = DateTime::parse_from_rfc3339(last) else {
        return false;
    };
    let last_local = last_dt.with_timezone(&Local);
    last_local.date_naive() == now_local.date_naive()
}

pub fn startup_catchup_due(schedule: &BackupSchedule) -> bool {
    if !schedule.enabled || !schedule.run_missed_on_startup {
        return false;
    }
    schedule_due(schedule, Local::now())
}
