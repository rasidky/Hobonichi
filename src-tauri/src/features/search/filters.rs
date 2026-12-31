#[derive(Debug, Clone, Default)]
pub struct GlobalSearchFilters {
    pub tag_id: Option<String>,
    pub project_id: Option<String>,
    pub after: Option<String>,
    pub before: Option<String>,
    pub file_ext: Option<String>,
    pub sql_dialect: Option<String>,
    pub favorites_only: bool,
}