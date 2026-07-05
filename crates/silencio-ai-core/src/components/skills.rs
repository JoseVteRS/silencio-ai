use crate::agents::AgentAdapter;
use crate::assets::bundled_skills;
use crate::components::Component;
use crate::env::Environment;
use crate::error::{io_err, Result};
use crate::registry::discover_skills;
use crate::types::{ComponentKind, FileOperation, InstallRequest};
use std::collections::BTreeMap;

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

        let mut by_name: BTreeMap<String, String> = BTreeMap::new();
        for skill in bundled_skills() {
            by_name.insert(skill.name, skill.content);
        }

        let project_skills = discover_skills(&env.skill_search_roots())?;
        for skill in project_skills {
            let content =
                std::fs::read_to_string(&skill.path).map_err(|e| io_err(&skill.path, e))?;
            by_name.insert(skill.name, content);
        }

        let mut ops = vec![FileOperation::create_dir(
            skills_dir.clone(),
            "ensure agent skills dir",
        )];

        for (name, content) in by_name {
            let dest_dir = skills_dir.join(&name);
            ops.push(FileOperation::create_dir(
                dest_dir.clone(),
                format!("ensure skill dir {name}"),
            ));
            ops.push(FileOperation::create_file(
                dest_dir.join("SKILL.md"),
                content,
                format!("install skill {name}"),
            ));
        }

        Ok(ops)
    }
}
