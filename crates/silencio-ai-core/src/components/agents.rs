use crate::agents::AgentAdapter;
use crate::assets::bundled_agents;
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct AgentsComponent;

impl Component for AgentsComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Agents
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let Some(agents_dir) = paths.agents_dir else {
            return Ok(vec![]);
        };

        let mut ops = vec![FileOperation::create_dir(
            agents_dir.clone(),
            "ensure agent sub-agents dir",
        )];

        for agent in bundled_agents(adapter.kind()) {
            ops.push(FileOperation::create_file(
                agents_dir.join(&agent.file_name),
                agent.content,
                format!("install sub-agent {}", agent.file_name),
            ));
        }

        Ok(ops)
    }
}
