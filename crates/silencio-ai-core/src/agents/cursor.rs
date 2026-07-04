use crate::agents::adapter::AgentAdapter;
use crate::agents::detect::detect_dir;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{AgentKind, AgentPaths, DetectionResult, InstallPlan, InstallRequest};

pub struct CursorAdapter;

impl AgentAdapter for CursorAdapter {
    fn kind(&self) -> AgentKind {
        AgentKind::Cursor
    }

    fn detect(&self, env: &Environment) -> Result<DetectionResult> {
        detect_dir(self.kind(), env.agent_config_dir(AgentKind::Cursor))
    }

    fn config_paths(&self, env: &Environment) -> AgentPaths {
        env.agent_paths(AgentKind::Cursor)
    }

    fn plan_install(&self, env: &Environment, request: &InstallRequest) -> Result<InstallPlan> {
        crate::planner::build_install_plan(env, self, request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use camino::Utf8PathBuf;
    use tempfile::tempdir;

    #[test]
    fn cursor_detects_existing_dir() {
        let tmp = tempdir().unwrap();
        let home = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let cursor = home.join(".cursor");
        std::fs::create_dir_all(&cursor).unwrap();
        let env = Environment {
            home: home.clone(),
            cwd: home,
        };
        let adapter = CursorAdapter;
        let result = adapter.detect(&env).unwrap();
        assert!(result.detected);
    }
}
