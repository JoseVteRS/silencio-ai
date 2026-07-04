use camino::Utf8PathBuf;
use silencio_ai_core::registry::{render_json, render_markdown};
use silencio_ai_core::types::SkillScope;
use silencio_ai_core::SkillEntry;

fn sample_skills() -> Vec<SkillEntry> {
    vec![
        SkillEntry {
            name: "orchestration".into(),
            description: "Coordinate specialized sub-agents for complex tasks.".into(),
            scope: SkillScope::Project,
            path: Utf8PathBuf::from("skills/orchestration/SKILL.md"),
            source_root: Utf8PathBuf::from("skills/orchestration"),
            version: Some("1.0.0".into()),
            tags: vec!["orchestration".into()],
        },
        SkillEntry {
            name: "rust-cli".into(),
            description: "Use when creating or modifying Rust CLI applications.".into(),
            scope: SkillScope::Project,
            path: Utf8PathBuf::from("skills/rust-cli/SKILL.md"),
            source_root: Utf8PathBuf::from("skills/rust-cli"),
            version: Some("1.0.0".into()),
            tags: vec!["rust".into(), "cli".into()],
        },
    ]
}

#[test]
fn registry_markdown_snapshot() {
    insta::assert_snapshot!(render_markdown(&sample_skills()));
}

#[test]
fn registry_json_snapshot() {
    let json = render_json(&sample_skills()).unwrap();
    insta::assert_json_snapshot!(serde_json::from_str::<serde_json::Value>(&json).unwrap());
}
