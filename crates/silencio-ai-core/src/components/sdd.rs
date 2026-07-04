use crate::agents::AgentAdapter;
use crate::assets::{template, AssetKey};
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct SddComponent;

impl Component for SddComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Sdd
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let content = template(AssetKey::SddWorkflow).to_string();
        let project_commands = env.project_ai_dir().join("commands");

        if let Some(commands_dir) = paths.commands_dir {
            return Ok(vec![
                FileOperation::create_dir(commands_dir.clone(), "ensure agent commands dir"),
                FileOperation::create_file(
                    commands_dir.join("sdd-workflow.md"),
                    content,
                    "install sdd workflow command",
                ),
            ]);
        }

        Ok(vec![
            FileOperation::create_dir(project_commands.clone(), "ensure project commands dir"),
            FileOperation::create_file(
                project_commands.join("sdd-workflow.md"),
                content,
                "install sdd workflow command",
            ),
        ])
    }
}
