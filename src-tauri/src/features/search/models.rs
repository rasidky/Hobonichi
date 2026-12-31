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

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSearch {
    pub id: String,
    pub name: String,
    pub query: String,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSavedSearchInput {
    pub name: String,
    pub query: String,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSavedSearchInput {
    pub id: String,
    pub name: Option<String>,
    pub query: Option<String>,
    pub sort_order: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchBenchmarkResult {
    pub iterations: i32,
    pub total_ms: f64,
    pub per_query_ms: Vec<SearchBenchmarkSample>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchBenchmarkSample {
    pub query: String,
    pub duration_ms: f64,
    pub hit_count: i32,
}