use crate::agents::AgentAdapter;
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct CommandsComponent;

impl Component for CommandsComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Commands
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let Some(commands_dir) = paths.commands_dir else {
            return Ok(vec![]);
        };
        let project_commands = env.cwd.join(".ai").join("commands");
        let mut ops = vec![FileOperation::create_dir(
            commands_dir.clone(),
            "ensure agent commands dir",
        )];
        if project_commands.is_dir() {
            for entry in walkdir::WalkDir::new(project_commands.as_std_path())
                .min_depth(1)
                .max_depth(2)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
            {
                let src = crate::fs::path_to_utf8(entry.path())?;
                let file_name = src.file_name().unwrap_or("command.md");
                let dest = commands_dir.join(file_name);
                ops.push(FileOperation {
                    path: dest,
                    kind: crate::types::FileOperationKind::CopyFile,
                    destructive: false,
                    backup_required: false,
                    content: Some(src.to_string()),
                    reason: format!("sync command {file_name}"),
                });
            }
        }
        Ok(ops)
    }
}
