mod adapter;
mod claude_code;
mod cursor;
mod detect;
mod opencode;

pub use adapter::AgentAdapter;
pub use claude_code::ClaudeCodeAdapter;
pub use cursor::CursorAdapter;
pub use opencode::OpenCodeAdapter;

use crate::env::Environment;
use crate::error::Result;
use crate::types::{AgentKind, DetectionResult};

pub fn adapter_for(agent: AgentKind) -> Result<Box<dyn AgentAdapter>> {
    Ok(match agent {
        AgentKind::ClaudeCode => Box::new(ClaudeCodeAdapter),
        AgentKind::Cursor => Box::new(CursorAdapter),
        AgentKind::OpenCode => Box::new(OpenCodeAdapter),
        other => {
            return Err(crate::error::SilencioError::UnsupportedAgent(
                other.to_string(),
            ));
        }
    })
}

pub fn detect_all(env: &Environment) -> Result<Vec<DetectionResult>> {
    [
        AgentKind::ClaudeCode,
        AgentKind::Cursor,
        AgentKind::OpenCode,
    ]
    .into_iter()
    .map(|agent| adapter_for(agent).and_then(|a| a.detect(env)))
    .collect()
}
