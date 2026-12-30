use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime};
use serde::Deserialize;

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurrenceRule {
    pub freq: String,
    #[serde(default = "default_interval")]
    pub interval: u32,
    pub until: Option<String>,
    #[serde(default)]
    pub by_weekday: Vec<u32>,
}

fn default_interval() -> u32 {
    1
}

pub fn parse_rule(raw: &str) -> AppResult<RecurrenceRule> {
    serde_json::from_str(raw).map_err(|err| AppError::validation(format!("invalid recurrence: {err}")))
}

fn parse_date(s: &str) -> AppResult<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .or_else(|_| {
            NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S%.f%z")
                .map(|dt| dt.date())
                .or_else(|_| NaiveDateTime::parse_from_str(&s[..19], "%Y-%m-%dT%H:%M:%S").map(|d| d.date()))
        })
        .map_err(|_| AppError::validation(format!("invalid date '{s}'")))
}

/// Expand recurring all-day or timed starts between range (inclusive dates for all-day).
pub fn expand_occurrence_starts(
    all_day: bool,
    start_at: &str,
    end_at: &str,
    rule_raw: &str,
    range_start: &str,
    range_end: &str,
    max_instances: usize,
) -> AppResult<Vec<(String, String)>> {
    let rule = parse_rule(rule_raw)?;
    let rs = parse_date(range_start)?;
    let re = parse_date(range_end)?;
    let until = rule
        .until
        .as_deref()
        .map(parse_date)
        .transpose()?
        .unwrap_or(re);

    let mut starts = Vec::new();
    if all_day {
        let mut cur = parse_date(start_at)?;
        let span = (parse_date(end_at)? - cur).num_days().max(0);
        while cur <= re && cur <= until && starts.len() < max_instances {
            if cur >= rs {
                let inst_end = cur + Duration::days(span);
                starts.push((cur.format("%Y-%m-%d").to_string(), inst_end.format("%Y-%m-%d").to_string()));
            }
            cur = next_day(cur, &rule)?;
        }
    } else {
        let base = NaiveDateTime::parse_from_str(&start_at[..19], "%Y-%m-%dT%H:%M:%S")
            .map_err(|_| AppError::validation("timed recurrence needs RFC3339 start"))?;
        let end_base = NaiveDateTime::parse_from_str(&end_at[..19], "%Y-%m-%dT%H:%M:%S")
            .map_err(|_| AppError::validation("timed recurrence needs RFC3339 end"))?;
        let span = end_base - base;
        let mut cur_date = base.date();
        let mut cur_dt = base;
        while cur_date <= re && cur_date <= until && starts.len() < max_instances {
            if cur_date >= rs && weekday_matches(cur_date, &rule) {
                let inst_end = cur_dt + span;
                starts.push((
                    cur_dt.format("%Y-%m-%dT%H:%M:%S").to_string(),
                    inst_end.format("%Y-%m-%dT%H:%M:%S").to_string(),
                ));
            }
            cur_date = next_day(cur_date, &rule)?;
            cur_dt = cur_dt + Duration::days(days_step(&rule));
        }
    }
    Ok(starts)
}

fn weekday_matches(d: NaiveDate, rule: &RecurrenceRule) -> bool {
    if rule.by_weekday.is_empty() {
        return true;
    }
    let wd = d.weekday().num_days_from_monday();
    rule.by_weekday.contains(&wd)
}

fn days_step(rule: &RecurrenceRule) -> i64 {
    match rule.freq.as_str() {
        "daily" => i64::from(rule.interval),
        "weekly" => 1,
        "monthly" => 1,
        _ => 1,
    }
}

fn next_day(cur: NaiveDate, rule: &RecurrenceRule) -> AppResult<NaiveDate> {
    match rule.freq.as_str() {
        "daily" => Ok(cur + Duration::days(i64::from(rule.interval))),
        "weekly" => {
            if rule.by_weekday.is_empty() {
                return Ok(cur + Duration::weeks(i64::from(rule.interval)));
            }
            let mut d = cur + Duration::days(1);
            for _ in 0..370 {
                if weekday_matches(d, rule) {
                    return Ok(d);
                }
                d += Duration::days(1);
            }
            Err(AppError::validation("recurrence expansion limit"))
        }
        "monthly" => {
            let (y, m) = if cur.month() == 12 {
                (cur.year() + 1, 1)
            } else {
                (cur.year(), cur.month() + rule.interval)
            };
            let day = cur.day().min(days_in_month(y, m));
            NaiveDate::from_ymd_opt(y, m, day).ok_or_else(|| AppError::validation("invalid monthly date"))
        }
        other => Err(AppError::validation(format!("unsupported recurrence freq '{other}'"))),
    }
}

/// Next due instant strictly after `current_due` (task roll-forward on complete).
/// Next due after completing an occurrence, or `None` when the series has ended (`until`).
pub fn next_due_after_complete(current_due: &str, rule_raw: &str) -> AppResult<Option<String>> {
    let rule = parse_rule(rule_raw)?;
    let next = next_due_after(current_due, rule_raw)?;
    if let Some(until) = rule.until.as_deref() {
        let until_d = parse_date(until)?;
        let next_d = parse_date(if next.len() >= 10 && next.contains('T') {
            &next[..10]
        } else {
            &next
        })?;
        if next_d > until_d {
            return Ok(None);
        }
    }
    Ok(Some(next))
}

pub fn next_due_after(current_due: &str, rule_raw: &str) -> AppResult<String> {
    let rule = parse_rule(rule_raw)?;
    if current_due.len() >= 19 && current_due.contains('T') {
        let base = NaiveDateTime::parse_from_str(&current_due[..19], "%Y-%m-%dT%H:%M:%S")
            .map_err(|_| AppError::validation("invalid task due datetime"))?;
        let next_date = next_day(base.date(), &rule)?;
        let next_dt = next_date.and_time(base.time());
        Ok(next_dt.format("%Y-%m-%dT%H:%M:%S").to_string())
    } else {
        let d = parse_date(current_due)?;
        let next = next_day(d, &rule)?;
        Ok(next.format("%Y-%m-%d").to_string())
    }
}

fn days_in_month(year: i32, month: u32) -> u32 {
    if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
            .unwrap()
            .pred_opt()
            .unwrap()
            .day()
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
            .unwrap()
            .pred_opt()
            .unwrap()
            .day()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_all_day_expands() {
        let rule = r#"{"freq":"daily","interval":1,"until":"2026-01-05"}"#;
        let out = expand_occurrence_starts(
            true,
            "2026-01-01",
            "2026-01-01",
            rule,
            "2026-01-01",
            "2026-01-10",
            50,
        )
        .unwrap();
        assert_eq!(out.len(), 5);
    }
}