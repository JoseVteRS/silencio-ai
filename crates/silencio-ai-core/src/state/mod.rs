use crate::env::Environment;
use crate::error::{io_err, Result, SilencioError};
use crate::types::{AgentKind, ComponentKind, InstallPlan, InstallRequest};
use camino::Utf8PathBuf;
use serde::{Deserialize, Serialize};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

pub const STATE_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectState {
    pub schema_version: u32,
    pub tool_version: String,
    pub installed_agents: Vec<AgentKind>,
    pub managed_files: Vec<Utf8PathBuf>,
    pub last_sync_unix: Option<u64>,
    pub registry_fingerprint: Option<String>,
    pub preset: Option<String>,
    pub enabled_components: Vec<ComponentKind>,
}

impl Default for ProjectState {
    fn default() -> Self {
        Self {
            schema_version: STATE_SCHEMA_VERSION,
            tool_version: crate::env::TOOL_VERSION.to_string(),
            installed_agents: vec![],
            managed_files: vec![],
            last_sync_unix: None,
            registry_fingerprint: None,
            preset: None,
            enabled_components: vec![],
        }
    }
}

pub fn load_project_state(env: &Environment) -> Result<ProjectState> {
    let path = env.project_state_path();
    if !path.exists() {
        return Ok(ProjectState::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_err(&path, e))?;
    serde_json::from_str(&raw).map_err(|e| SilencioError::Parse {
        path,
        message: e.to_string(),
    })
}

pub fn save_project_state(env: &Environment, state: &ProjectState) -> Result<()> {
    let path = env.project_state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
    }
    let raw =
        serde_json::to_string_pretty(state).map_err(|e| SilencioError::State(e.to_string()))?;
    fs::write(&path, raw).map_err(|e| io_err(&path, e))
}

pub fn is_managed_file(path: &Utf8PathBuf, state: &ProjectState) -> bool {
    state.managed_files.iter().any(|managed| managed == path)
        || fs::read_to_string(path)
            .map(|content| content.contains(crate::env::MANAGED_MARKER))
            .unwrap_or(false)
}

pub fn mark_managed(path: &Utf8PathBuf, state: &mut ProjectState) {
    if !state.managed_files.iter().any(|p| p == path) {
        state.managed_files.push(path.clone());
    }
}

pub fn touch_sync(state: &mut ProjectState) {
    state.last_sync_unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs());
}

pub fn record_install(
    state: &mut ProjectState,
    plan: &InstallPlan,
    request: &InstallRequest,
    fingerprint: Option<String>,
) {
    if !state.installed_agents.contains(&plan.target.agent) {
        state.installed_agents.push(plan.target.agent);
    }
    state.preset = Some(format!("{:?}", request.preset).to_lowercase());
    state.enabled_components = request.components.clone();
    if let Some(fp) = fingerprint {
        state.registry_fingerprint = Some(fp);
    }
    touch_sync(state);
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupEntry {
    pub original: Utf8PathBuf,
    pub backup: Utf8PathBuf,
    pub created_unix: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct BackupIndex {
    pub entries: Vec<BackupEntry>,
}

pub fn backup_dir(env: &Environment) -> Utf8PathBuf {
    env.project_ai_dir().join("backups")
}

pub fn load_backup_index(env: &Environment) -> Result<BackupIndex> {
    let path = backup_dir(env).join("index.json");
    if !path.exists() {
        return Ok(BackupIndex::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_err(&path, e))?;
    serde_json::from_str(&raw).map_err(|e| SilencioError::Parse {
        path,
        message: e.to_string(),
    })
}

pub fn save_backup_index(env: &Environment, index: &BackupIndex) -> Result<()> {
    let dir = backup_dir(env);
    fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let path = dir.join("index.json");
    let raw =
        serde_json::to_string_pretty(index).map_err(|e| SilencioError::State(e.to_string()))?;
    fs::write(&path, raw).map_err(|e| io_err(&path, e))
}

use camino::Utf8Path;

pub fn create_backup(env: &Environment, original: &Utf8Path) -> Result<BackupEntry> {
    let dir = backup_dir(env);
    fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let file_name = original
        .file_name()
        .map(|n| format!("{stamp}-{n}"))
        .unwrap_or_else(|| format!("{stamp}-backup"));
    let backup_path = dir.join(file_name);
    fs::copy(original, &backup_path).map_err(|e| io_err(original, e))?;
    Ok(BackupEntry {
        original: original.to_path_buf(),
        backup: backup_path,
        created_unix: stamp,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn roundtrip_project_state() {
        let tmp = tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let env = Environment {
            home: Utf8PathBuf::from("/home/user"),
            cwd: root,
        };
        let mut state = ProjectState::default();
        state.installed_agents.push(AgentKind::Cursor);
        save_project_state(&env, &state).unwrap();
        let loaded = load_project_state(&env).unwrap();
        assert_eq!(loaded.installed_agents, vec![AgentKind::Cursor]);
    }
}
