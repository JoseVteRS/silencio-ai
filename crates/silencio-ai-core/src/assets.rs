use crate::types::AgentKind;
use include_dir::{include_dir, Dir, File};

static ASSETS: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/assets");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKey {
    Persona,
    Permissions,
    Memory,
    McpServers,
    SddScaffoldReadme,
    SddScaffoldState,
}

impl AssetKey {
    pub fn template(self) -> &'static str {
        match self {
            AssetKey::Persona => include_str!("../assets/persona/persona.md"),
            AssetKey::Permissions => include_str!("../assets/permissions/permissions.json"),
            AssetKey::Memory => include_str!("../assets/memory/PROJECT.md"),
            AssetKey::McpServers => include_str!("../assets/mcp/servers.json"),
            AssetKey::SddScaffoldReadme => include_str!("../assets/sdd/scaffold-readme.md"),
            AssetKey::SddScaffoldState => include_str!("../assets/sdd/scaffold-state.md"),
        }
    }
}

pub fn template(key: AssetKey) -> &'static str {
    key.template()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundledFile {
    pub file_name: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundledSkill {
    pub name: String,
    pub content: String,
}

pub fn bundled_sdd_files() -> Vec<BundledFile> {
    let Some(sdd) = ASSETS.get_dir("sdd") else {
        return vec![];
    };
    let mut out = Vec::new();
    collect_bundled_md_files(sdd, |name| !name.starts_with("scaffold-"), &mut out);
    out
}

/// Alias kept for callers that treat SDD phases as agent commands.
pub fn bundled_sdd_commands() -> Vec<BundledFile> {
    bundled_sdd_files()
}

pub fn bundled_agents(kind: AgentKind) -> Vec<BundledFile> {
    let Some(agents) = ASSETS.get_dir("agents") else {
        return vec![];
    };
    let tool = kind.as_str();
    let mut out = Vec::new();
    walk_md_files(agents, &mut |file| {
        if agent_file_matches(file, tool) {
            push_md_file(file, &mut out);
        }
    });
    out
}

fn agent_file_matches(file: &File<'_>, tool: &str) -> bool {
    let path = file.path();
    let components: Vec<_> = path
        .components()
        .filter(|c| {
            !matches!(
                c,
                std::path::Component::RootDir | std::path::Component::CurDir
            )
        })
        .collect();
    let orchestrator = std::ffi::OsStr::new("orchestrator.md");
    let tool_dir = std::ffi::OsStr::new(tool);
    let agents_dir = std::ffi::OsStr::new("agents");
    match components.as_slice() {
        [first, second] if first.as_os_str() == agents_dir => second.as_os_str() == orchestrator,
        [first] => first.as_os_str() == orchestrator,
        [first, second, _] if first.as_os_str() == agents_dir => second.as_os_str() == tool_dir,
        [first, _] => first.as_os_str() == tool_dir,
        _ => false,
    }
}

fn collect_bundled_md_files(
    dir: &Dir<'_>,
    include: impl Fn(&str) -> bool + Copy,
    out: &mut Vec<BundledFile>,
) {
    walk_md_files(dir, &mut |file| {
        let Some(name) = file.path().file_name().and_then(|n| n.to_str()) else {
            return;
        };
        if !include(name) {
            return;
        }
        push_md_file(file, out);
    });
}

fn push_md_file(file: &File<'_>, out: &mut Vec<BundledFile>) {
    let Some(name) = file.path().file_name().and_then(|n| n.to_str()) else {
        return;
    };
    let Some(content) = file.contents_utf8() else {
        return;
    };
    out.push(BundledFile {
        file_name: name.to_string(),
        content: content.to_string(),
    });
}

pub fn bundled_skills() -> Vec<BundledSkill> {
    let Some(skills) = ASSETS.get_dir("skills") else {
        return vec![];
    };
    let mut out = Vec::new();
    collect_bundled_skills(skills, &mut out);
    out
}

fn collect_bundled_skills(dir: &Dir<'_>, out: &mut Vec<BundledSkill>) {
    walk_md_files(dir, &mut |file| {
        if file.path().file_name() != Some(std::ffi::OsStr::new("SKILL.md")) {
            return;
        }
        let Some(parent) = file.path().parent() else {
            return;
        };
        let Some(name) = parent.file_name().and_then(|n| n.to_str()) else {
            return;
        };
        let Some(content) = file.contents_utf8() else {
            return;
        };
        out.push(BundledSkill {
            name: name.to_string(),
            content: content.to_string(),
        });
    });
}

fn walk_md_files(dir: &Dir<'_>, visit: &mut dyn FnMut(&File<'_>)) {
    for file in dir.files() {
        if file.path().extension() == Some(std::ffi::OsStr::new("md")) {
            visit(file);
        }
    }
    for sub in dir.dirs() {
        walk_md_files(sub, visit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::parse_frontmatter;
    use camino::Utf8Path;

    #[test]
    fn embedded_templates_are_non_empty() {
        for key in [
            AssetKey::Persona,
            AssetKey::Permissions,
            AssetKey::Memory,
            AssetKey::McpServers,
            AssetKey::SddScaffoldReadme,
            AssetKey::SddScaffoldState,
        ] {
            assert!(!template(key).is_empty());
        }
    }

    #[test]
    fn templates_include_managed_marker() {
        assert!(template(AssetKey::Persona).contains("managed-by: silencio-ai-rs"));
        assert!(template(AssetKey::Memory).contains("managed-by: silencio-ai-rs"));
    }

    #[test]
    fn bundled_catalog_is_populated() {
        let phases = bundled_sdd_files();
        assert_eq!(phases.len(), 8);
        assert!(phases.iter().any(|f| f.file_name == "explore.md"));
        assert!(phases.iter().any(|f| f.file_name == "sdd-init.md"));

        assert_eq!(bundled_agents(AgentKind::Cursor).len(), 1);
        assert_eq!(bundled_agents(AgentKind::OpenCode).len(), 2);
        assert!(bundled_agents(AgentKind::OpenCode)
            .iter()
            .any(|f| f.file_name == "silencio-orchestrator.md"));
        assert!(!bundled_agents(AgentKind::Cursor)
            .iter()
            .any(|f| f.file_name == "silencio-orchestrator.md"));
        assert_eq!(bundled_skills().len(), 3);
    }

    #[test]
    fn bundled_skills_parse_frontmatter() {
        for skill in bundled_skills() {
            let path = Utf8Path::new("SKILL.md");
            parse_frontmatter(path, &skill.content).expect("valid frontmatter");
        }
    }
}
