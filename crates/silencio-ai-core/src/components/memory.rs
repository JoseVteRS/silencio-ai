use crate::agents::AgentAdapter;
use crate::assets::{template, AssetKey};
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct MemoryComponent;

impl Component for MemoryComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Memory
    }

    fn plan(
        &self,
        env: &Environment,
        _adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let memory_dir = env.project_ai_dir().join("memory");
        let dest = memory_dir.join("PROJECT.md");
        let content = template(AssetKey::Memory).to_string();
        Ok(vec![
            FileOperation::create_dir(memory_dir, "ensure memory dir"),
            FileOperation::create_file(dest, content, "install project memory"),
        ])
    }
}
