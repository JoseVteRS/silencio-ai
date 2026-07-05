use crate::agents::AgentAdapter;
use crate::assets::{template, AssetKey};
use crate::components::component_for;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{FileOperation, InstallPlan, InstallRequest};

pub fn build_install_plan(
    env: &Environment,
    adapter: &dyn AgentAdapter,
    request: &InstallRequest,
) -> Result<InstallPlan> {
    let mut operations = vec![];
    for component in &request.components {
        let planner = component_for(*component);
        operations.extend(planner.plan(env, adapter, request)?);
    }
    Ok(InstallPlan {
        target: request.target.clone(),
        preset: request.preset,
        operations,
    })
}

pub fn init_project(env: &Environment) -> Result<Vec<FileOperation>> {
    let ai = env.project_ai_dir();
    let mut ops = vec![
        FileOperation::create_dir(ai.join("agents"), "init agents dir"),
        FileOperation::create_dir(ai.join("skills"), "init skills dir"),
        FileOperation::create_dir(ai.join("commands"), "init commands dir"),
        FileOperation::create_dir(ai.join("registry"), "init registry dir"),
        FileOperation::create_dir(ai.join("sdd"), "init sdd dir"),
        FileOperation::create_dir(ai.join("memory"), "init memory dir"),
    ];

    let state_path = env.project_state_path();
    if !state_path.exists() {
        let state = crate::state::ProjectState::default();
        let content = serde_json::to_string_pretty(&state)
            .map_err(|e| crate::error::SilencioError::State(e.to_string()))?;
        ops.push(FileOperation::create_file(
            state_path,
            content,
            "init project state",
        ));
    }

    let sdd_readme = ai.join("sdd").join("README.md");
    if !sdd_readme.exists() {
        ops.push(FileOperation::create_file(
            sdd_readme,
            template(AssetKey::SddScaffoldReadme),
            "init sdd readme",
        ));
    }

    let sdd_state = ai.join("sdd").join("state.md");
    if !sdd_state.exists() {
        ops.push(FileOperation::create_file(
            sdd_state,
            template(AssetKey::SddScaffoldState),
            "init sdd state",
        ));
    }

    let memory = ai.join("memory").join("PROJECT.md");
    if !memory.exists() {
        ops.push(FileOperation::create_file(
            memory,
            template(AssetKey::Memory),
            "init project memory",
        ));
    }

    let agents_md = env.cwd.join("AGENTS.md");
    if !agents_md.exists() {
        ops.push(FileOperation::create_file(
            agents_md,
            default_agents_md(),
            "init AGENTS.md",
        ));
    }

    Ok(ops)
}

fn default_agents_md() -> String {
    format!(
        "{marker}\n\n# AGENTS.md\n\nManaged by silencio-ai. Customize project guidance here.\n",
        marker = crate::env::MANAGED_MARKER
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn init_scaffolds_sdd_and_memory() {
        let tmp = tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let env = Environment {
            home: root.join("home"),
            cwd: root.clone(),
        };
        let ops = init_project(&env).unwrap();
        let paths: Vec<_> = ops.iter().map(|op| op.path.to_string()).collect();
        assert!(paths.iter().any(|p| p.ends_with(".ai/sdd/README.md")));
        assert!(paths.iter().any(|p| p.ends_with(".ai/sdd/state.md")));
        assert!(paths.iter().any(|p| p.ends_with(".ai/memory/PROJECT.md")));
    }
}
