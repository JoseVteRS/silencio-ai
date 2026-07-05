use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ComponentKind {
    Skills,
    Sdd,
    Persona,
    Mcp,
    Permissions,
    Commands,
    Memory,
    Registry,
    AgentsMd,
    Agents,
}

impl ComponentKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ComponentKind::Skills => "skills",
            ComponentKind::Sdd => "sdd",
            ComponentKind::Persona => "persona",
            ComponentKind::Mcp => "mcp",
            ComponentKind::Permissions => "permissions",
            ComponentKind::Commands => "commands",
            ComponentKind::Memory => "memory",
            ComponentKind::Registry => "registry",
            ComponentKind::AgentsMd => "agents-md",
            ComponentKind::Agents => "agents",
        }
    }
}

impl fmt::Display for ComponentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::str::FromStr for ComponentKind {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "skills" => Ok(ComponentKind::Skills),
            "sdd" => Ok(ComponentKind::Sdd),
            "persona" => Ok(ComponentKind::Persona),
            "mcp" => Ok(ComponentKind::Mcp),
            "permissions" => Ok(ComponentKind::Permissions),
            "commands" => Ok(ComponentKind::Commands),
            "memory" => Ok(ComponentKind::Memory),
            "registry" => Ok(ComponentKind::Registry),
            "agents-md" | "agents_md" => Ok(ComponentKind::AgentsMd),
            "agents" => Ok(ComponentKind::Agents),
            other => Err(format!("unsupported component: {other}")),
        }
    }
}
