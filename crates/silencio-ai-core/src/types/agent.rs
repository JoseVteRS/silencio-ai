use camino::Utf8PathBuf;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentKind {
    ClaudeCode,
    Cursor,
    OpenCode,
    Codex,
    Windsurf,
    GeminiCli,
}

impl AgentKind {
    pub fn all() -> &'static [AgentKind] {
        &[
            AgentKind::ClaudeCode,
            AgentKind::Cursor,
            AgentKind::OpenCode,
            AgentKind::Codex,
            AgentKind::Windsurf,
            AgentKind::GeminiCli,
        ]
    }

    pub fn as_str(self) -> &'static str {
        match self {
            AgentKind::ClaudeCode => "claude-code",
            AgentKind::Cursor => "cursor",
            AgentKind::OpenCode => "opencode",
            AgentKind::Codex => "codex",
            AgentKind::Windsurf => "windsurf",
            AgentKind::GeminiCli => "gemini-cli",
        }
    }
}

impl fmt::Display for AgentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for AgentKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "claude-code" => Ok(AgentKind::ClaudeCode),
            "cursor" => Ok(AgentKind::Cursor),
            "opencode" => Ok(AgentKind::OpenCode),
            "codex" => Ok(AgentKind::Codex),
            "windsurf" => Ok(AgentKind::Windsurf),
            "gemini-cli" => Ok(AgentKind::GeminiCli),
            other => Err(format!("unsupported agent: {other}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectionResult {
    pub agent: AgentKind,
    pub detected: bool,
    pub config_dir: Option<Utf8PathBuf>,
    pub details: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentPaths {
    pub config_dir: Utf8PathBuf,
    pub skills_dir: Option<Utf8PathBuf>,
    pub commands_dir: Option<Utf8PathBuf>,
    pub agents_dir: Option<Utf8PathBuf>,
    pub mcp_config: Option<Utf8PathBuf>,
    pub mcp_servers_key: Option<String>,
}
