use crate::agents::AgentAdapter;
use crate::env::Environment;
use crate::error::Result;
use crate::types::{ComponentKind, FileOperation, InstallRequest};

pub trait Component {
    fn kind(&self) -> ComponentKind;

    fn plan(
        &self,
        env: &Environment,
        adapter: &dyn AgentAdapter,
        request: &InstallRequest,
    ) -> Result<Vec<FileOperation>>;
}

pub mod agents;
pub mod agents_md;
pub mod commands;
pub mod mcp;
pub mod memory;
pub mod permissions;
pub mod persona;
pub mod registry;
pub mod sdd;
pub mod skills;

pub use agents::AgentsComponent;
pub use agents_md::AgentsMdComponent;
pub use commands::CommandsComponent;
pub use mcp::McpComponent;
pub use memory::MemoryComponent;
pub use permissions::PermissionsComponent;
pub use persona::PersonaComponent;
pub use registry::RegistryComponent;
pub use sdd::SddComponent;
pub use skills::SkillsComponent;

pub fn component_for(kind: ComponentKind) -> Box<dyn Component> {
    match kind {
        ComponentKind::AgentsMd => Box::new(AgentsMdComponent),
        ComponentKind::Skills => Box::new(SkillsComponent),
        ComponentKind::Registry => Box::new(RegistryComponent),
        ComponentKind::Commands => Box::new(CommandsComponent),
        ComponentKind::Sdd => Box::new(SddComponent),
        ComponentKind::Agents => Box::new(AgentsComponent),
        ComponentKind::Persona => Box::new(PersonaComponent),
        ComponentKind::Permissions => Box::new(PermissionsComponent),
        ComponentKind::Memory => Box::new(MemoryComponent),
        ComponentKind::Mcp => Box::new(McpComponent),
    }
}
