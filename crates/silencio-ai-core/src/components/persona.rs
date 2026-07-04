use crate::agents::AgentAdapter;
use crate::assets::{template, AssetKey};
use crate::components::Component;
use crate::env::Environment;
use crate::error::{io_err, Result};
use crate::types::{ComponentKind, FileOperation, InstallRequest};
use std::fs;

pub struct PersonaComponent;

impl Component for PersonaComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Persona
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let dest = paths.config_dir.join("persona.md");
        let project_override = env.project_ai_dir().join("persona").join("persona.md");
        let content = if project_override.is_file() {
            fs::read_to_string(&project_override).map_err(|e| io_err(&project_override, e))?
        } else {
            template(AssetKey::Persona).to_string()
        };
        Ok(vec![FileOperation::create_file(
            dest,
            content,
            "install persona",
        )])
    }
}
