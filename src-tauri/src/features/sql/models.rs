use serde::{Deserialize, Serialize};

use crate::features::notes::models::Tag;

pub const DIALECT_ORACLE: &str = "oracle";
pub const DIALECT_MYSQL: &str = "mysql";
pub const DIALECT_POSTGRES: &str = "postgres";
pub const DIALECT_SQLITE: &str = "sqlite";
pub const DIALECT_MSSQL: &str = "mssql";
pub const DIALECT_GENERIC: &str = "generic";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SqlFolder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptSummary {
    pub id: String,
    pub title: String,
    pub dialect: String,
    pub db_version: Option<String>,
    pub folder_id: Option<String>,
    pub is_favorite: bool,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub archived_at: Option<String>,
    pub description: String,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedNoteSummary {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkedTaskSummary {
    pub id: String,
    pub title: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptDetail {
    pub script: ScriptSummary,
    pub body: String,
    pub content_hash: String,
    pub external_change: bool,
    pub linked_notes: Vec<LinkedNoteSummary>,
    pub linked_tasks: Vec<LinkedTaskSummary>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListScriptsInput {
    #[serde(default)]
    pub trash: bool,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub favorites: bool,
    pub folder_id: Option<String>,
    #[serde(default)]
    pub unfiled: bool,
    pub dialect: Option<String>,
    pub tag_id: Option<String>,
    #[serde(default)]
    pub query: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateScriptInput {
    pub title: Option<String>,
    pub body: Option<String>,
    pub description: Option<String>,
    pub dialect: Option<String>,
    pub db_version: Option<String>,
    pub folder_id: Option<String>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveScriptInput {
    pub id: String,
    pub title: String,
    pub body: String,
    pub description: String,
    pub dialect: String,
    pub db_version: Option<String>,
    pub base_hash: String,
    #[serde(default)]
    pub force: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveScriptInput {
    pub id: String,
    pub folder_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptFlagsInput {
    pub id: String,
    pub is_favorite: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateFolderInput {
    pub name: String,
    pub parent_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameFolderInput {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetScriptTagsInput {
    pub script_id: String,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub script_id: String,
    pub title: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub hits: Vec<SearchHit>,
    pub query: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFailure {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub imported: Vec<ScriptSummary>,
    pub failed: Vec<FileFailure>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub exported: usize,
    pub files: Vec<String>,
    pub failed: Vec<FileFailure>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportScriptInput {
    pub id: String,
    pub destination_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportScriptsInput {
    pub ids: Vec<String>,
    pub destination_dir: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptVersionSummary {
    pub id: String,
    pub script_id: String,
    pub title: String,
    pub dialect: String,
    pub content_hash: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptVersionDetail {
    pub id: String,
    pub script_id: String,
    pub title: String,
    pub description: String,
    pub dialect: String,
    pub db_version: Option<String>,
    pub body: String,
    pub content_hash: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreScriptVersionInput {
    pub script_id: String,
    pub version_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SqlTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub body_template: String,
    pub dialect: String,
    pub db_version: Option<String>,
    pub is_system: bool,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSqlTemplateInput {
    pub name: String,
    pub description: Option<String>,
    pub body_template: String,
    pub dialect: Option<String>,
    pub db_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSqlTemplateInput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub body_template: String,
    pub dialect: String,
    pub db_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateScriptFromTemplateInput {
    pub template_id: String,
    pub title: Option<String>,
    pub folder_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SqlArchiveDailyReport {
    pub id: String,
    pub archive_date: String,
    pub script_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDailyScriptsInput {
    pub client_local_date: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDailyScriptsResult {
    pub report: SqlArchiveDailyReport,
    pub archived_script_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptLinkNoteInput {
    pub script_id: String,
    pub note_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScriptLinkTaskInput {
    pub script_id: String,
    pub task_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DialectCount {
    pub dialect: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSqlStats {
    pub total_active: i64,
    pub favorites: i64,
    pub archived: i64,
    pub recent: Vec<ScriptSummary>,
    pub dialect_counts: Vec<DialectCount>,
}