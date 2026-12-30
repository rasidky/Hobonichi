use serde::{Deserialize, Serialize};

use crate::features::notes::models::Tag;

pub const DUPLICATE_SKIP: &str = "skip";
pub const DUPLICATE_KEEP_BOTH: &str = "keep_both";
pub const DUPLICATE_LINK: &str = "link";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFolder {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileSummary {
    pub id: String,
    pub display_name: String,
    pub original_filename: String,
    pub file_extension: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<i64>,
    pub storage_mode: String,
    pub folder_id: Option<String>,
    pub project_id: Option<String>,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub created_at: String,
    pub updated_at: String,
    pub imported_at: Option<String>,
    pub archive_date: Option<String>,
    pub reporting_date: Option<String>,
    pub description: String,
    pub ref_status: Option<String>,
    pub content_hash: String,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLinkedNote {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLinkedTask {
    pub id: String,
    pub title: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLinkedScript {
    pub id: String,
    pub title: String,
    pub dialect: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileDetail {
    pub file: FileSummary,
    /// Absolute path readable by the shell (managed or referenced).
    pub absolute_path: String,
    #[serde(default)]
    pub linked_notes: Vec<FileLinkedNote>,
    #[serde(default)]
    pub linked_tasks: Vec<FileLinkedTask>,
    #[serde(default)]
    pub linked_scripts: Vec<FileLinkedScript>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLinkNoteInput {
    pub file_id: String,
    pub note_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLinkTaskInput {
    pub file_id: String,
    pub task_id: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileLinkScriptInput {
    pub file_id: String,
    pub script_id: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilePreview {
    pub kind: String,
    pub mime_type: Option<String>,
    pub text: Option<String>,
    pub data_base64: Option<String>,
    pub too_large: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionCount {
    pub extension: String,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardFileStats {
    pub total_active: i64,
    pub favorites: i64,
    pub trash_count: i64,
    pub broken_refs: i64,
    pub managed_bytes_total: i64,
    pub attachments_dir_bytes: u64,
    pub recent: Vec<FileSummary>,
    pub extension_counts: Vec<ExtensionCount>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListFilesInput {
    #[serde(default)]
    pub trash: bool,
    #[serde(default)]
    pub favorites: bool,
    #[serde(default)]
    pub pinned: bool,
    pub folder_id: Option<String>,
    #[serde(default)]
    pub unfiled: bool,
    pub tag_id: Option<String>,
    pub project_id: Option<String>,
    pub extension: Option<String>,
    pub archive_date: Option<String>,
    pub archive_from: Option<String>,
    pub archive_to: Option<String>,
    pub storage_mode: Option<String>,
    #[serde(default)]
    pub query: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportFilesInput {
    pub paths: Vec<String>,
    #[serde(default = "default_managed")]
    pub storage_mode: String,
    pub folder_id: Option<String>,
    pub project_id: Option<String>,
    pub archive_date: Option<String>,
    pub reporting_date: Option<String>,
    #[serde(default = "default_skip")]
    pub on_duplicate: String,
    #[serde(default)]
    pub link_as_note: bool,
    #[serde(default)]
    pub link_as_sql: bool,
}

fn default_managed() -> String {
    "managed".into()
}
fn default_skip() -> String {
    DUPLICATE_SKIP.into()
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportDirectoryInput {
    pub directory: String,
    #[serde(default = "default_managed")]
    pub storage_mode: String,
    pub folder_id: Option<String>,
    pub project_id: Option<String>,
    pub archive_date: Option<String>,
    pub reporting_date: Option<String>,
    #[serde(default = "default_skip")]
    pub on_duplicate: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFileInput {
    pub id: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub folder_id: Option<Option<String>>,
    pub project_id: Option<Option<String>>,
    pub archive_date: Option<Option<String>>,
    pub reporting_date: Option<Option<String>>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveFileInput {
    pub id: String,
    pub folder_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFlagsInput {
    pub id: String,
    pub is_favorite: Option<bool>,
    pub is_pinned: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetFileTagsInput {
    pub file_id: String,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportFileInput {
    pub id: String,
    pub destination_path: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportFilesInput {
    pub ids: Vec<String>,
    pub destination_dir: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicateMatch {
    pub existing_id: String,
    pub display_name: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportItemResult {
    pub file: Option<FileSummary>,
    pub skipped: bool,
    pub linked_existing_id: Option<String>,
    pub path: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportFilesResult {
    pub items: Vec<ImportItemResult>,
    pub failed: Vec<FileFailure>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileFailure {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchHit {
    pub file_id: String,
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
pub struct ExportResult {
    pub exported: usize,
    pub files: Vec<String>,
    pub failed: Vec<FileFailure>,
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