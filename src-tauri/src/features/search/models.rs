use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchInput {
    pub query: String,
    #[serde(default)]
    pub entity_types: Vec<String>,
    pub project_id: Option<String>,
    pub tag_id: Option<String>,
    #[serde(default)]
    pub include_trash: bool,
    #[serde(default)]
    pub include_archived: bool,
    #[serde(default = "default_limit")]
    pub limit: i32,
    #[serde(default)]
    pub offset: i32,
}

fn default_limit() -> i32 {
    40
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchHit {
    pub entity_type: String,
    pub entity_id: String,
    pub title: String,
    pub snippet: String,
    pub context: String,
    pub updated_at: String,
    /// Higher = more relevant (deterministic composite score).
    pub score: f64,
    pub is_favorite: bool,
    pub is_archived: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobalSearchResult {
    pub hits: Vec<GlobalSearchHit>,
    pub query: String,
    pub total_estimate: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchIndexStatus {
    pub schema_version: i32,
    pub last_rebuild_at: Option<String>,
    pub tasks_indexed: i64,
    pub events_indexed: i64,
    pub projects_indexed: i64,
}