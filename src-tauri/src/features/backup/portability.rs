use std::path::Path;

use crate::core::error::AppResult;
use crate::core::paths;
use crate::features::backup::models::WorkspaceRootConfig;

pub fn get_workspace_root_config(app_data_dir: &Path, current_root: &Path) -> WorkspaceRootConfig {
    let default_root = paths::default_workspace_root(app_data_dir);
    let override_root = paths::read_configured_workspace_root(app_data_dir);
    let is_overridden = override_root.is_some();
    WorkspaceRootConfig {
        workspace_root: current_root.display().to_string(),
        default_root: default_root.display().to_string(),
        is_overridden,
    }
}

pub fn set_workspace_root(app_data_dir: &Path, workspace_root: &Path) -> AppResult<()> {
    paths::write_configured_workspace_root(app_data_dir, workspace_root)
}

pub fn clear_workspace_root_override(app_data_dir: &Path) -> AppResult<()> {
    let file = paths::workspace_root_config_file(app_data_dir);
    if file.is_file() {
        std::fs::remove_file(file)?;
    }
    Ok(())
}
