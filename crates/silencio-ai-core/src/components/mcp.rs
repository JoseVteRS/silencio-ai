use crate::agents::AgentAdapter;
use crate::assets::{template, AssetKey};
use crate::components::Component;
use crate::env::Environment;
use crate::error::{io_err, Result, SilencioError};
use crate::types::{ComponentKind, FileOperation, InstallRequest};
use serde_json::{json, Value};
use std::fs;

pub struct McpComponent;

impl Component for McpComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Mcp
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let (Some(mcp_config), Some(servers_key)) = (paths.mcp_config, paths.mcp_servers_key)
        else {
            return Ok(vec![]);
        };

        let project_override = env.project_ai_dir().join("mcp").join("servers.json");
        let servers_raw = if project_override.is_file() {
            fs::read_to_string(&project_override).map_err(|e| io_err(&project_override, e))?
        } else {
            template(AssetKey::McpServers).to_string()
        };

        let servers: Value =
            serde_json::from_str(&servers_raw).map_err(|e| SilencioError::Parse {
                path: project_override,
                message: e.to_string(),
            })?;

        let overlay = json!({ servers_key: servers });
        let content = serde_json::to_string_pretty(&overlay)
            .map_err(|e| SilencioError::State(e.to_string()))?;

        Ok(vec![FileOperation::merge_json(
            mcp_config,
            content,
            "install mcp servers",
        )])
    }
}
