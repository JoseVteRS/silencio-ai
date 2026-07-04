use crate::env::Environment;
use crate::error::{io_err, Result};
use crate::registry::{discover_skills, parse_frontmatter};
use crate::state::load_project_state;
use crate::types::{DoctorIssue, DoctorReport, DoctorSeverity};
use std::fs;

pub fn run_doctor(env: &Environment) -> Result<DoctorReport> {
    let mut issues = vec![];

    let ai_dir = env.project_ai_dir();
    if !ai_dir.is_dir() {
        issues.push(DoctorIssue {
            severity: DoctorSeverity::Warning,
            message: "project .ai directory is missing; run `silencio-ai init`".into(),
            path: Some(ai_dir),
        });
    }

    let state_path = env.project_state_path();
    if state_path.exists() {
        if let Err(err) = load_project_state(env) {
            issues.push(DoctorIssue {
                severity: DoctorSeverity::Error,
                message: format!("invalid project state: {err}"),
                path: Some(state_path),
            });
        }
    }

    let registry_md = env.registry_dir().join("skill-registry.md");
    let registry_json = env.registry_dir().join("skill-registry.json");
    if !registry_md.exists() || !registry_json.exists() {
        issues.push(DoctorIssue {
            severity: DoctorSeverity::Warning,
            message: "skill registry is missing; run `silencio-ai registry refresh`".into(),
            path: Some(env.registry_dir()),
        });
    }

    let roots = env.skill_search_roots();
    match discover_skills(&roots) {
        Ok(skills) => {
            for skill in &skills {
                if !skill.path.exists() {
                    issues.push(DoctorIssue {
                        severity: DoctorSeverity::Error,
                        message: format!("broken skill path for {}", skill.name),
                        path: Some(skill.path.clone()),
                    });
                }
            }
            if skills.is_empty() {
                issues.push(DoctorIssue {
                    severity: DoctorSeverity::Info,
                    message: "no skills discovered".into(),
                    path: None,
                });
            }
        }
        Err(err) => issues.push(DoctorIssue {
            severity: DoctorSeverity::Error,
            message: format!("skill scan failed: {err}"),
            path: None,
        }),
    }

    for (scope, root) in roots {
        if !root.is_dir() {
            continue;
        }
        for entry in walkdir::WalkDir::new(root.as_std_path())
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name() == "SKILL.md")
        {
            let path = crate::fs::path_to_utf8(entry.path())?;
            let content = fs::read_to_string(&path).map_err(|e| io_err(&path, e))?;
            if parse_frontmatter(&path, &content).is_err() {
                issues.push(DoctorIssue {
                    severity: DoctorSeverity::Error,
                    message: "invalid skill frontmatter".into(),
                    path: Some(path),
                });
            }
            let _ = scope;
        }
    }

    Ok(DoctorReport { issues })
}

#[cfg(test)]
mod tests {
    use super::*;
    use camino::Utf8PathBuf;
    use tempfile::tempdir;

    #[test]
    fn doctor_warns_without_ai_dir() {
        let tmp = tempdir().unwrap();
        let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let env = Environment {
            home: root.clone(),
            cwd: root,
        };
        let report = run_doctor(&env).unwrap();
        assert!(report.issues.iter().any(|i| i.message.contains(".ai")));
    }
}
