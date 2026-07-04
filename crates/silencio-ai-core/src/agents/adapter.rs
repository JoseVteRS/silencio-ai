use crate::env::Environment;
use crate::error::Result;
use crate::types::{AgentKind, AgentPaths, DetectionResult, InstallPlan, InstallRequest};

pub trait AgentAdapter {
    fn kind(&self) -> AgentKind;

    fn detect(&self, env: &Environment) -> Result<DetectionResult>;

    fn config_paths(&self, env: &Environment) -> AgentPaths;

    fn plan_install(&self, env: &Environment, request: &InstallRequest) -> Result<InstallPlan>;
}
