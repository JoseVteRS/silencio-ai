mod agent;
mod component;
mod file_op;
mod install;
mod preset;
mod report;
mod skill;

pub use agent::{AgentKind, AgentPaths, DetectionResult};
pub use component::ComponentKind;
pub use file_op::{FileOperation, FileOperationKind};
pub use install::{InstallPlan, InstallRequest, InstallTarget};
pub use preset::Preset;
pub use report::{DoctorIssue, DoctorReport, DoctorSeverity, ExecutionReport};
pub use skill::SkillScope;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_minimal_components() {
        let components = Preset::Minimal.components();
        assert!(components.contains(&ComponentKind::AgentsMd));
        assert!(components.contains(&ComponentKind::Skills));
        assert!(components.contains(&ComponentKind::Registry));
    }

    #[test]
    fn preset_developer_includes_sdd_ecosystem() {
        let components = Preset::Developer.components();
        assert!(components.contains(&ComponentKind::Sdd));
        assert!(components.contains(&ComponentKind::Agents));
        assert!(components.contains(&ComponentKind::Skills));
    }
}
