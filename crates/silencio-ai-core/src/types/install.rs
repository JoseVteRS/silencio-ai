use crate::types::agent::AgentKind;
use crate::types::component::ComponentKind;
use crate::types::file_op::FileOperation;
use crate::types::preset::Preset;
use camino::Utf8PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallTarget {
    pub agent: AgentKind,
    pub project_root: Utf8PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallRequest {
    pub target: InstallTarget,
    pub preset: Preset,
    pub components: Vec<ComponentKind>,
    pub dry_run: bool,
    pub allow_unmanaged_overwrite: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallPlan {
    pub target: InstallTarget,
    pub preset: Preset,
    pub operations: Vec<FileOperation>,
}
