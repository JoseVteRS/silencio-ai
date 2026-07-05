use crate::types::component::ComponentKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Preset {
    Minimal,
    Developer,
    Full,
    Custom,
}

impl Preset {
    pub fn components(self) -> Vec<ComponentKind> {
        match self {
            Preset::Minimal => vec![
                ComponentKind::AgentsMd,
                ComponentKind::Skills,
                ComponentKind::Registry,
            ],
            Preset::Developer => vec![
                ComponentKind::AgentsMd,
                ComponentKind::Skills,
                ComponentKind::Registry,
                ComponentKind::Commands,
                ComponentKind::Sdd,
                ComponentKind::Agents,
            ],
            Preset::Full => vec![
                ComponentKind::AgentsMd,
                ComponentKind::Skills,
                ComponentKind::Registry,
                ComponentKind::Commands,
                ComponentKind::Sdd,
                ComponentKind::Agents,
                ComponentKind::Mcp,
                ComponentKind::Persona,
                ComponentKind::Permissions,
                ComponentKind::Memory,
            ],
            Preset::Custom => vec![],
        }
    }
}

impl std::str::FromStr for Preset {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "minimal" => Ok(Preset::Minimal),
            "developer" => Ok(Preset::Developer),
            "full" => Ok(Preset::Full),
            "custom" => Ok(Preset::Custom),
            other => Err(format!("unsupported preset: {other}")),
        }
    }
}
