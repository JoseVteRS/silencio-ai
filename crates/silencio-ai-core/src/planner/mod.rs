use crate::agents::AgentAdapter;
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
