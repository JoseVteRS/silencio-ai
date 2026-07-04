use crate::error::{io_err, Result, SilencioError};
use crate::types::SkillScope;
use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillFrontmatter {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillEntry {
    pub name: String,
    pub description: String,
    pub scope: SkillScope,
    pub path: Utf8PathBuf,
    pub source_root: Utf8PathBuf,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

pub fn parse_frontmatter(path: &Utf8Path, content: &str) -> Result<SkillFrontmatter> {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("---") {
        return Err(SilencioError::InvalidSkillFrontmatter {
            path: path.to_path_buf(),
        });
    }
    let rest = trimmed.trim_start_matches("---").trim_start();
    let end = rest
        .find("\n---")
        .ok_or_else(|| SilencioError::InvalidSkillFrontmatter {
            path: path.to_path_buf(),
        })?;
    let yaml = &rest[..end];
    serde_yaml::from_str(yaml).map_err(|_| SilencioError::InvalidSkillFrontmatter {
        path: path.to_path_buf(),
    })
}

pub fn discover_skills(roots: &[(SkillScope, Utf8PathBuf)]) -> Result<Vec<SkillEntry>> {
    let mut by_name: BTreeMap<String, SkillEntry> = BTreeMap::new();

    let mut ordered: Vec<_> = roots.to_vec();
    ordered.sort_by_key(|(scope, _)| match scope {
        SkillScope::Global => 0,
        SkillScope::Project => 1,
    });

    for (scope, root) in ordered {
        if !root.is_dir() {
            continue;
        }
        for entry in walkdir::WalkDir::new(root.as_std_path())
            .min_depth(1)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_name() != "SKILL.md" {
                continue;
            }
            let skill_md = crate::fs::path_to_utf8(entry.path())?;
            let content = fs::read_to_string(&skill_md).map_err(|e| io_err(&skill_md, e))?;
            let frontmatter = parse_frontmatter(&skill_md, &content)?;
            let skill_dir = skill_md.parent().unwrap_or(&skill_md).to_path_buf();
            let entry = SkillEntry {
                name: frontmatter.name.clone(),
                description: frontmatter.description,
                scope,
                path: skill_md.clone(),
                source_root: skill_dir,
                version: frontmatter.version,
                tags: frontmatter.tags,
            };
            by_name.insert(frontmatter.name, entry);
        }
    }

    Ok(by_name.into_values().collect())
}

pub fn fingerprint(skills: &[SkillEntry]) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    for skill in skills {
        skill.name.hash(&mut hasher);
        skill.path.hash(&mut hasher);
    }
    format!("{:x}", hasher.finish())
}

pub fn render_markdown(skills: &[SkillEntry]) -> String {
    let mut out = String::from("# Skill Registry\n\n");
    for skill in skills {
        out.push_str(&format!("## {}\n\n", skill.name));
        out.push_str(&format!("Description: {}\n\n", skill.description));
        out.push_str(&format!("Scope: {}\n\n", skill.scope));
        out.push_str(&format!("Path: {}\n\n", skill.path));
        if !skill.tags.is_empty() {
            out.push_str(&format!("Tags: {}\n\n", skill.tags.join(", ")));
        }
    }
    out
}

pub fn render_json(skills: &[SkillEntry]) -> Result<String> {
    serde_json::to_string_pretty(skills).map_err(|e| SilencioError::State(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn parses_frontmatter() {
        let content = r#"---
name: rust-cli
description: Rust CLI skill
version: 1.0.0
tags:
  - rust
  - cli
---
Body
"#;
        let fm = parse_frontmatter(Utf8Path::new("SKILL.md"), content).unwrap();
        assert_eq!(fm.name, "rust-cli");
        assert_eq!(fm.tags, vec!["rust", "cli"]);
    }

    #[test]
    fn project_skill_overrides_global() {
        let tmp = tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let project = root.join("skills").join("demo");
        let global = root.join("global").join("skills").join("demo");
        fs::create_dir_all(&project).unwrap();
        fs::create_dir_all(&global).unwrap();
        fs::write(
            project.join("SKILL.md"),
            "---\nname: demo\ndescription: project\n---\n",
        )
        .unwrap();
        fs::write(
            global.join("SKILL.md"),
            "---\nname: demo\ndescription: global\n---\n",
        )
        .unwrap();
        let skills = discover_skills(&[
            (SkillScope::Project, root.join("skills")),
            (SkillScope::Global, root.join("global").join("skills")),
        ])
        .unwrap();
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].description, "project");
    }
}
