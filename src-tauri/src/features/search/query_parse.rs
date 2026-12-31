use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedSearchQuery {
    pub free_text: String,
    pub entity_types: Vec<String>,
    pub tag: Option<String>,
    pub project: Option<String>,
    pub is_favorite: bool,
    pub is_archived: bool,
    pub is_trash: bool,
    pub after: Option<String>,
    pub before: Option<String>,
    pub ext: Option<String>,
    pub dialect: Option<String>,
}

/// Splits `raw` into FTS free text plus structured filters (`type:`, `tag:`, `after:`, etc.).
pub fn parse_search_query(raw: &str) -> ParsedSearchQuery {
    let mut out = ParsedSearchQuery::default();
    let mut types: HashSet<String> = HashSet::new();
    let mut free = Vec::new();

    for token in tokenize(raw) {
        if let Some((key, value)) = split_modifier(&token) {
            let key = key.to_ascii_lowercase();
            let value = value.trim().to_string();
            if value.is_empty() {
                continue;
            }
            match key.as_str() {
                "type" | "types" => {
                    for part in value.split(',') {
                        let t = normalize_entity_type(part.trim());
                        if !t.is_empty() {
                            types.insert(t);
                        }
                    }
                }
                "tag" => out.tag = Some(value),
                "project" => out.project = Some(value),
                "is" => match value.to_ascii_lowercase().as_str() {
                    "favorite" | "favourite" => out.is_favorite = true,
                    "archived" => out.is_archived = true,
                    "trash" => out.is_trash = true,
                    _ => {}
                },
                "after" => out.after = Some(value),
                "before" => out.before = Some(value),
                "ext" => out.ext = Some(value.trim_start_matches('.').to_ascii_lowercase()),
                "dialect" => out.dialect = Some(value.to_ascii_lowercase()),
                _ => free.push(token),
            }
        } else {
            free.push(token);
        }
    }

    out.entity_types = types.into_iter().collect();
    out.entity_types.sort();
    out.free_text = free.join(" ").trim().to_string();
    out
}

fn normalize_entity_type(raw: &str) -> String {
    match raw.to_ascii_lowercase().as_str() {
        "notes" | "note" => "note".into(),
        "tasks" | "task" => "task".into(),
        "sql" | "scripts" | "script" => "sql".into(),
        "files" | "file" => "file".into(),
        "journal" | "journals" => "journal".into(),
        "events" | "event" | "calendar" => "event".into(),
        "projects" | "project" => "project".into(),
        _ => raw.to_ascii_lowercase(),
    }
}

fn split_modifier(token: &str) -> Option<(&str, &str)> {
    let (key, value) = token.split_once(':')?;
    if key.is_empty() || key.contains(' ') {
        return None;
    }
    Some((key, value))
}

fn tokenize(raw: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    let mut in_quote = false;
    for ch in raw.chars() {
        match ch {
            '"' => {
                in_quote = !in_quote;
            }
            c if c.is_whitespace() && !in_quote => {
                if !cur.is_empty() {
                    tokens.push(cur.clone());
                    cur.clear();
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_type_and_free_text() {
        let p = parse_search_query("deploy type:task type:note");
        assert_eq!(p.free_text, "deploy");
        assert!(p.entity_types.contains(&"task".to_string()));
        assert!(p.entity_types.contains(&"note".to_string()));
    }

    #[test]
    fn parses_dates_and_ext() {
        let p = parse_search_query("budget ext:pdf after:2026-01-01 before:2026-12-31");
        assert_eq!(p.free_text, "budget");
        assert_eq!(p.ext.as_deref(), Some("pdf"));
        assert_eq!(p.after.as_deref(), Some("2026-01-01"));
        assert_eq!(p.before.as_deref(), Some("2026-12-31"));
    }

    #[test]
    fn quoted_phrase_stays_together() {
        let p = parse_search_query(r#""exact phrase" tag:work"#);
        assert_eq!(p.free_text, "exact phrase");
        assert_eq!(p.tag.as_deref(), Some("work"));
    }
}