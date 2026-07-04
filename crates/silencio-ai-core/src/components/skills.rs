use crate::agents::AgentAdapter;
use crate::components::Component;
use crate::env::Environment;
use crate::error::Result;
use crate::registry::discover_skills;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub struct SkillsComponent;

impl Component for SkillsComponent {
    fn kind(&self) -> ComponentKind {
        ComponentKind::Skills
    }

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        _request: &InstallRequest,
    ) -> Result<Vec<FileOperation>> {
        let paths = adapter.config_paths(env);
        let Some(skills_dir) = paths.skills_dir else {
            return Ok(vec![]);
        };
        let mut ops = vec![FileOperation::create_dir(
            skills_dir.clone(),
            "ensure agent skills dir",
        )];
        let project_skills = discover_skills(&env.skill_search_roots())?;
        for skill in project_skills {
            let dest_dir = skills_dir.join(&skill.name);
            ops.push(FileOperation::create_dir(
                dest_dir.clone(),
                format!("ensure skill dir {}", skill.name),
            ));
            let content = std::fs::read_to_string(&skill.path)
                .map_err(|e| crate::error::io_err(&skill.path, e))?;
            ops.push(FileOperation::create_file(
                dest_dir.join("SKILL.md"),
                content,
                format!("install skill {}", skill.name),
            ));
        }
        Ok(ops)
    }
}
