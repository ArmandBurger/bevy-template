use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TemplateManifest {
    pub placeholders: HashMap<String, String>,
    #[serde(default)]
    pub rewrites: Vec<Rewrite>,
    #[serde(default)]
    pub bulk_rewrites: Vec<BulkRewrite>,
    #[serde(default)]
    pub path_renames: Vec<PathRename>,
    #[serde(default)]
    pub generated_files: Vec<GeneratedFile>,
    #[serde(default)]
    pub subsystems: Vec<Subsystem>,
    #[serde(default)]
    pub symlinks: Vec<Symlink>,
}

#[derive(Debug, Deserialize)]
pub struct Rewrite {
    pub file: String,
    pub find: String,
    pub replace_from: String,
}

#[derive(Debug, Deserialize)]
pub struct BulkRewrite {
    pub glob: String,
    pub find: String,
    pub replace_from: String,
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct PathRename {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Deserialize)]
pub struct GeneratedFile {
    pub to: String,
    pub template: String,
    pub when: String,
}

#[derive(Debug, Deserialize)]
pub struct Subsystem {
    pub name: String,
    #[serde(default)]
    pub when_disabled_delete: Vec<String>,
    pub when_disabled_strip_cargo_workspace_member: Option<String>,
    pub when_disabled_strip_cargo_workspace_dep: Option<String>,
    pub when_disabled_strip_root_dep: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Symlink {
    pub link: String,
    pub target: String,
    #[serde(default = "default_symlink_kind")]
    pub kind: String,
}

fn default_symlink_kind() -> String {
    "directory".to_string()
}

impl TemplateManifest {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("reading manifest {}", path.display()))?;
        let parsed: Self = toml::from_str(&raw)
            .with_context(|| format!("parsing manifest {}", path.display()))?;
        Ok(parsed)
    }
}
