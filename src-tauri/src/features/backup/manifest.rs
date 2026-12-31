use serde::{Deserialize, Serialize};

pub const BACKUP_FORMAT_VERSION: u32 = 1;
pub const MANIFEST_NAME: &str = "manifest.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub format_version: u32,
    pub backup_id: String,
    pub backup_type: String,
    pub app_version: String,
    pub schema_versions: Vec<String>,
    pub created_at: String,
    pub description: Option<String>,
    pub completion_status: String,
    pub encrypted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_backup_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain_root_id: Option<String>,
    pub workspace_root_hint: Option<String>,
    pub files: Vec<ManifestFileEntry>,
    pub excluded: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestFileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

impl BackupManifest {
    pub fn is_complete(&self) -> bool {
        self.completion_status == "complete" && self.format_version == BACKUP_FORMAT_VERSION
    }
}