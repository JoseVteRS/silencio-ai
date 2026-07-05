use crate::agents::AgentAdapter;
use crate::assets::bundled_sdd_files;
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
        let project_commands = env.project_ai_dir().join("commands");
        let commands = bundled_sdd_files();

        if let Some(commands_dir) = paths.commands_dir {
            let mut ops = vec![FileOperation::create_dir(
                commands_dir.clone(),
                "ensure agent commands dir",
            )];
            for cmd in commands {
                ops.push(FileOperation::create_file(
                    commands_dir.join(&cmd.file_name),
                    cmd.content,
                    format!("install sdd command {}", cmd.file_name),
                ));
            }
            return Ok(ops);
        }

        let mut ops = vec![FileOperation::create_dir(
            project_commands.clone(),
            "ensure project commands dir",
        )];
        for cmd in commands {
            ops.push(FileOperation::create_file(
                project_commands.join(&cmd.file_name),
                cmd.content,
                format!("install sdd command {}", cmd.file_name),
            ));
        }
        Ok(ops)
    }
}
