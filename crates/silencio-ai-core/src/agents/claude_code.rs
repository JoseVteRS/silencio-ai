use crate::agents::adapter::AgentAdapter;
use crate::agents::detect::detect_dir;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{AgentKind, AgentPaths, DetectionResult, InstallPlan, InstallRequest};

pub struct ClaudeCodeAdapter;

impl AgentAdapter for ClaudeCodeAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::ClaudeCode
    }

    fn detect(&self, env: &Environment) -> Result<DetectionResult> {
        detect_dir(self.kind(), env.agent_config_dir(AgentKind::ClaudeCode))
    }

    fn config_paths(&self, env: &Environment) -> AgentPaths {
        env.agent_paths(AgentKind::ClaudeCode)
    }

    fn plan_install(&self, env: &Environment, request: &InstallRequest) -> Result<InstallPlan> {
        crate::planner::build_install_plan(env, self, request)
    }
}
