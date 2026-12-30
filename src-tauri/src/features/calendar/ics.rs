use std::path::Path;

use crate::core::error::{AppError, AppResult};
use crate::features::calendar::models::CreateEventInput;

#[derive(Debug, Clone)]
pub struct ParsedIcsEvent {
    pub title: String,
    pub description: String,
    pub start_at: String,
    pub end_at: String,
    pub all_day: bool,
    pub uid: Option<String>,
}

pub fn parse_ics_text(raw: &str) -> AppResult<Vec<ParsedIcsEvent>> {
    let unfolded = unfold_lines(raw);
    let mut events = Vec::new();
    let mut in_event = false;
    let mut title = String::new();
    let mut description = String::new();
    let mut dtstart = String::new();
    let mut dtend = String::new();
    let mut uid: Option<String> = None;

    for line in unfolded.lines() {
        let line = line.trim();
        if line == "BEGIN:VEVENT" {
            in_event = true;
            title.clear();
            description.clear();
            dtstart.clear();
            dtend.clear();
            uid = None;
            continue;
        }
        if line == "END:VEVENT" {
            if in_event && !dtstart.is_empty() {
                let all_day = is_date_only(&dtstart);
                let start_at = normalize_ics_datetime(&dtstart, all_day)?;
                let end_at = if dtend.is_empty() {
                    start_at.clone()
                } else {
                    normalize_ics_datetime(&dtend, is_date_only(&dtend))?
                };
                events.push(ParsedIcsEvent {
                    title: if title.is_empty() {
                        "(Imported event)".into()
                    } else {
                        title.clone()
                    },
                    description: description.clone(),
                    start_at,
                    end_at,
                    all_day,
                    uid: uid.clone(),
                });
            }
            in_event = false;
            continue;
        }
        if !in_event {
            continue;
        }
        let (key, val) = split_property(line);
        match key {
            "SUMMARY" => title = val,
            "DESCRIPTION" => description = val.replace("\\n", "\n"),
            "DTSTART" => dtstart = val,
            "DTEND" => dtend = val,
            "UID" => uid = Some(val),
            _ => {}
        }
    }
    Ok(events)
}

pub fn read_ics_file(path: &Path) -> AppResult<Vec<ParsedIcsEvent>> {
    let raw = std::fs::read_to_string(path).map_err(AppError::Io)?;
    parse_ics_text(&raw)
}

fn unfold_lines(raw: &str) -> String {
    let mut out = String::new();
    for line in raw.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(last) = out.chars().last() {
                if last == '\n' {
                    out.pop();
                }
            }
            out.push_str(line.trim_start());
            out.push('\n');
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn split_property(line: &str) -> (&str, String) {
    let Some((k, v)) = line.split_once(':') else {
        return ("", String::new());
    };
    let key = k.split(';').next().unwrap_or(k).to_ascii_uppercase();
    (key, v.trim().to_string())
}

fn is_date_only(raw: &str) -> bool {
    let s = raw.trim();
    s.len() == 8 && s.chars().all(|c| c.is_ascii_digit())
}

fn normalize_ics_datetime(raw: &str, all_day: bool) -> AppResult<String> {
    let s = raw.trim();
    if all_day {
        if s.len() >= 8 {
            let d = &s[0..8];
            return Ok(format!(
                "{}-{}-{}",
                &d[0..4],
                &d[4..6],
                &d[6..8]
            ));
        }
        return Err(AppError::validation("invalid ICS date"));
    }
    if s.len() < 15 {
        return Err(AppError::validation("invalid ICS datetime"));
    }
    let date = &s[0..8];
    let time = &s[9..15];
    Ok(format!(
        "{}-{}-{}T{}:{}:{}",
        &date[0..4],
        &date[4..6],
        &date[6..8],
        &time[0..2],
        &time[2..4],
        &time[4..6]
    ))
}

pub fn export_events_ics(
    product_id: &str,
    events: &[(String, String, String, String, bool, String)],
) -> String {
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//MyHobonichi//");
    out.push_str(product_id);
    out.push_str("//EN\r\nCALSCALE:GREGORIAN\r\nMETHOD:PUBLISH\r\n");
    for (id, title, desc, start, all_day, end) in events {
        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str("UID:");
        out.push_str(id);
        out.push_str("@hobonichi.local\r\n");
        out.push_str("SUMMARY:");
        out.push_str(&escape_ics_text(title));
        out.push_str("\r\n");
        if !desc.is_empty() {
            out.push_str("DESCRIPTION:");
            out.push_str(&escape_ics_text(desc));
            out.push_str("\r\n");
        }
        out.push_str("DTSTART");
        if *all_day {
            out.push_str(";VALUE=DATE:");
            out.push_str(&to_ics_date(start));
        } else {
            out.push_str(':');
            out.push_str(&to_ics_datetime(start));
        }
        out.push_str("\r\nDTEND");
        if *all_day {
            out.push_str(";VALUE=DATE:");
            out.push_str(&to_ics_date(end));
        } else {
            out.push_str(':');
            out.push_str(&to_ics_datetime(end));
        }
        out.push_str("\r\nEND:VEVENT\r\n");
    }
    out.push_str("END:VCALENDAR\r\n");
    out
}

fn escape_ics_text(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

fn to_ics_date(iso: &str) -> String {
    let d = &iso[0..10].replace('-', "");
    d.to_string()
}

fn to_ics_datetime(iso: &str) -> String {
    let clean: String = iso
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == 'T')
        .take(15)
        .collect();
    if clean.len() >= 15 {
        format!("{}T{}Z", &clean[0..8], &clean[9..15])
    } else {
        format!("{}T000000Z", to_ics_date(iso))
    }
}

pub fn to_create_input(ev: &ParsedIcsEvent) -> CreateEventInput {
    CreateEventInput {
        title: ev.title.clone(),
        description: Some(ev.description.clone()),
        category_id: None,
        project_id: None,
        location: None,
        all_day: ev.all_day,
        start_at: ev.start_at.clone(),
        end_at: ev.end_at.clone(),
        timezone: None,
        recurrence_rule: None,
        reminder_minutes: None,
    }
}