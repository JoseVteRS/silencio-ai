use crate::agents::AgentAdapter;
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::registry::{discover_skills, render_json, render_markdown};
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct RegistryComponent;

impl Component for RegistryComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Registry
    }

    fn plan(
        &self,
        env: &Environment,
        _adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let skills = discover_skills(&env.skill_search_roots())?;
        let md = render_markdown(&skills);
        let json = render_json(&skills)?;
        let dir = env.registry_dir();
        Ok(vec![
            FileOperation::create_dir(dir.clone(), "ensure registry dir"),
            FileOperation::create_file(
                dir.join("skill-registry.md"),
                md,
                "install skill registry markdown",
            ),
            FileOperation::create_file(
                dir.join("skill-registry.json"),
                json,
                "install skill registry json",
            ),
        ])
    }
}
