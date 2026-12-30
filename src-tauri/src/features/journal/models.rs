use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntrySummary {
    pub id: String,
    pub entry_date: String,
    pub title: String,
    pub excerpt: String,
    pub is_favorite: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryDetail {
    pub entry: JournalEntrySummary,
    pub body: String,
    pub content_hash: String,
    pub tags: Vec<crate::features::notes::models::Tag>,
    pub links: Vec<JournalLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalLink {
    pub entity_type: String,
    pub entity_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalTemplate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub body_template: String,
    pub is_system: bool,
    pub is_default_daily: bool,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GetJournalByDateInput {
    pub entry_date: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveJournalInput {
    pub id: String,
    pub title: String,
    pub body: String,
    pub content_hash: Option<String>,
    pub tag_ids: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyTemplateInput {
    pub entry_id: String,
    pub template_id: String,
    pub append: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListJournalInput {
    pub from_date: Option<String>,
    pub to_date: Option<String>,
    pub favorites_only: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateJournalTemplateInput {
    pub name: String,
    pub description: Option<String>,
    pub body_template: String,
    pub is_default_daily: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateJournalTemplateInput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub body_template: String,
    pub is_default_daily: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalSearchHit {
    pub entry_id: String,
    pub entry_date: String,
    pub title: String,
    pub snippet: String,
}