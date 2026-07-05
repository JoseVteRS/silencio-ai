pub mod agents;
pub mod assets;
pub mod components;
pub mod doctor;
pub mod env;
pub mod error;
pub mod fs;
pub mod merge;
pub mod pipeline;
pub mod planner;
pub mod registry;
pub mod state;
pub mod types;

pub use agents::{
    adapter_for, detect_all, AgentAdapter, ClaudeCodeAdapter, CursorAdapter, OpenCodeAdapter,
};
pub use assets::{bundled_agents, bundled_sdd_commands, bundled_sdd_files, bundled_skills};
pub use assets::{template, AssetKey, BundledFile, BundledSkill};
pub use doctor::run_doctor;
pub use env::Environment;
pub use error::{Result, SilencioError};
pub use merge::merge_json_value;
pub use pipeline::{execute_operations, refresh_registry, ExecuteOptions};
pub use planner::{build_install_plan, init_project};
pub use registry::{discover_skills, fingerprint, render_json, render_markdown, SkillEntry};
pub use state::{
    create_backup, load_backup_index, load_project_state, record_install, save_backup_index,
    save_project_state, BackupEntry, BackupIndex, ProjectState,
};
pub use types::*;
