#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKey {
    Persona,
    Permissions,
    Memory,
    SddWorkflow,
    McpServers,
}

impl AssetKey {
    pub fn template(self) -> &'static str {
        match self {
            AssetKey::Persona => include_str!("../assets/persona/persona.md"),
            AssetKey::Permissions => include_str!("../assets/permissions/permissions.json"),
            AssetKey::Memory => include_str!("../assets/memory/PROJECT.md"),
            AssetKey::SddWorkflow => include_str!("../assets/sdd/sdd-workflow.md"),
            AssetKey::McpServers => include_str!("../assets/mcp/servers.json"),
        }
    }
}

pub fn template(key: AssetKey) -> &'static str {
    key.template()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_templates_are_non_empty() {
        for key in [
            AssetKey::Persona,
            AssetKey::Permissions,
            AssetKey::Memory,
            AssetKey::SddWorkflow,
            AssetKey::McpServers,
        ] {
            assert!(!template(key).is_empty());
        }
    }

    #[test]
    fn templates_include_managed_marker() {
        assert!(template(AssetKey::Persona).contains("managed-by: silencio-ai-rs"));
        assert!(template(AssetKey::Memory).contains("managed-by: silencio-ai-rs"));
    }
}
