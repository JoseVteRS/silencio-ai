use crate::agents::AgentAdapter;
use crate::components::Component;
use crate::env::{Environment, MANAGED_MARKER};
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct AgentsMdComponent;

impl Component for AgentsMdComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::AgentsMd
    }

    fn plan(
        &self,
        env: &Environment,
        _adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let path = env.cwd.join("AGENTS.md");
        let content = if path.exists() {
            std::fs::read_to_string(&path).unwrap_or_default()
        } else {
            String::new()
        };
        if content.contains(MANAGED_MARKER) || content.is_empty() {
            let body =
                format!("{MANAGED_MARKER}\n\n# AGENTS.md\n\nProject guidance for AI assistants.\n");
            Ok(vec![FileOperation::create_file(
                path,
                body,
                "ensure AGENTS.md",
            )])
        } else {
            Ok(vec![])
        }
    }
}
