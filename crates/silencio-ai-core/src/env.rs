use crate::error::{io_err, Result};
use crate::types::{AgentKind, AgentPaths, SkillScope};
use camino::{Utf8Path, Utf8PathBuf};
use std::env;

pub const MANAGED_MARKER: &str = "<!-- managed-by: silencio-ai-rs -->";
pub const TOOL_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct Environment {
    pub home: Utf8PathBuf,
    pub cwd: Utf8PathBuf,
}

impl Environment {
    pub fn detect() -> Result<Self> {
        let home = env::var("HOME")
            .map(Utf8PathBuf::from)
            .map_err(|_| crate::error::SilencioError::State("HOME not set".into()))?;
        let cwd = env::current_dir()
            .map_err(|e| io_err(".", e))?
            .try_into()
            .map_err(|_| crate::error::SilencioError::State("cwd is not valid UTF-8".into()))?;
        Ok(Self { home, cwd })
    }

    pub fn with_project_root(&self, project_root: impl AsRef<Utf8Path>) -> Self {
        Self {
            home: self.home.clone(),
            cwd: project_root.as_ref().to_path_buf(),
        }
    }

    pub fn project_ai_dir(&self) -> Utf8PathBuf {
        self.cwd.join(".ai")
    }

    pub fn project_state_path(&self) -> Utf8PathBuf {
        self.project_ai_dir().join("state.json")
    }

    pub fn global_state_path(&self) -> Utf8PathBuf {
        self.home.join(".silencio-ai-rs").join("state.json")
    }

    pub fn registry_dir(&self) -> Utf8PathBuf {
        self.project_ai_dir().join("registry")
    }

    pub fn skill_search_roots(&self) -> Vec<(SkillScope, Utf8PathBuf)> {
        vec![
            (SkillScope::Project, self.cwd.join("skills")),
            (SkillScope::Project, self.project_ai_dir().join("skills")),
            (SkillScope::Project, self.cwd.join(".claude").join("skills")),
            (SkillScope::Project, self.cwd.join(".cursor").join("skills")),
            (SkillScope::Global, self.home.join(".claude").join("skills")),
            (SkillScope::Global, self.home.join(".cursor").join("skills")),
            (
                SkillScope::Global,
                self.home.join(".config").join("opencode").join("skills"),
            ),
        ]
    }

    pub fn agent_config_dir(&self, agent: AgentKind) -> Utf8PathBuf {
        match agent {
            AgentKind::ClaudeCode => self.home.join(".claude"),
            AgentKind::Cursor => self.home.join(".cursor"),
            AgentKind::OpenCode => self.home.join(".config").join("opencode"),
            AgentKind::Codex => self.home.join(".codex"),
            AgentKind::Windsurf => self.home.join(".windsurf"),
            AgentKind::GeminiCli => self.home.join(".config").join("gemini"),
        }
    }

    pub fn agent_paths(&self, agent: AgentKind) -> AgentPaths {
        let config_dir = self.agent_config_dir(agent);
        let skills_dir = Some(config_dir.join("skills"));
        let commands_dir = match agent {
            AgentKind::OpenCode => Some(config_dir.join("commands")),
            AgentKind::Cursor => Some(config_dir.join("commands")),
            _ => None,
        };
        let agents_dir = match agent {
            AgentKind::Cursor => Some(config_dir.join("agents")),
            AgentKind::ClaudeCode => Some(config_dir.join("agents")),
            AgentKind::OpenCode => Some(config_dir.join("agent")),
            _ => None,
        };
        let (mcp_config, mcp_servers_key) = match agent {
            AgentKind::Cursor | AgentKind::ClaudeCode => (
                Some(config_dir.join("mcp.json")),
                Some("mcpServers".to_string()),
            ),
            AgentKind::OpenCode => (
                Some(config_dir.join("opencode.json")),
                Some("mcp".to_string()),
            ),
            _ => (None, None),
        };
        AgentPaths {
            config_dir,
            skills_dir,
            commands_dir,
            agents_dir,
            mcp_config,
            mcp_servers_key,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_paths_are_under_cwd() {
        let env = Environment {
            home: Utf8PathBuf::from("/home/user"),
            cwd: Utf8PathBuf::from("/tmp/project"),
        };
        assert_eq!(env.project_ai_dir(), "/tmp/project/.ai");
        assert_eq!(env.registry_dir(), "/tmp/project/.ai/registry");
    }
}
