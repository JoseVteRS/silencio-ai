use crate::env::Environment;
use crate::error::{io_err, Result, SilencioError};
use crate::merge::merge_json_value;
use crate::registry::{discover_skills, fingerprint, render_json, render_markdown};
use crate::state::{mark_managed, save_project_state, touch_sync, ProjectState};
use crate::types::{ExecutionReport, FileOperation, FileOperationKind};
use serde_json::{Map, Value};
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExecuteOptions {
    pub dry_run: bool,
    pub allow_unmanaged_overwrite: bool,
}

pub fn execute_operations(
    env: &Environment,
    operations: &[FileOperation],
    state: &mut ProjectState,
    options: ExecuteOptions,
) -> Result<ExecutionReport> {
    let mut report = ExecutionReport {
        applied: vec![],
        skipped: vec![],
        backed_up: vec![],
        dry_run: options.dry_run,
    };

    for op in operations {
        match execute_one(env, op, state, options, &mut report) {
            Ok(()) => {}
            Err(SilencioError::RefusingToOverwrite { path }) => {
                report.skipped.push(path);
            }
            Err(err) => return Err(err),
        }
    }

    if !options.dry_run {
        touch_sync(state);
        save_project_state(env, state)?;
    }

    Ok(report)
}

fn execute_one(
    env: &Environment,
    op: &FileOperation,
    state: &mut ProjectState,
    options: ExecuteOptions,
    report: &mut ExecutionReport,
) -> Result<()> {
    if let Some(parent) = op.path.parent() {
        if options.dry_run {
            report.applied.push(op.path.clone());
            return Ok(());
        }
        if !parent.exists()
            && matches!(
                op.kind,
                FileOperationKind::CreateDir | FileOperationKind::CreateFile
            )
        {
            fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
        }
    }

    let exists = op.path.exists();
    let is_merge = matches!(
        op.kind,
        FileOperationKind::MergeJson | FileOperationKind::MergeToml
    );

    // Merge operations preserve existing user config instead of overwriting it.
    if exists
        && !is_merge
        && !crate::state::is_managed_file(&op.path, state)
        && !options.allow_unmanaged_overwrite
    {
        return Err(SilencioError::RefusingToOverwrite {
            path: op.path.clone(),
        });
    }

    if options.dry_run {
        report.applied.push(op.path.clone());
        return Ok(());
    }

    if exists && op.backup_required {
        let entry = crate::state::create_backup(env, &op.path)?;
        let mut index = crate::state::load_backup_index(env)?;
        index.entries.push(entry.clone());
        crate::state::save_backup_index(env, &index)?;
        report.backed_up.push(entry.backup);
    }

    match op.kind {
        FileOperationKind::CreateDir => {
            fs::create_dir_all(&op.path).map_err(|e| io_err(&op.path, e))?;
        }
        FileOperationKind::CreateFile | FileOperationKind::UpdateFile => {
            let content = op.content.clone().unwrap_or_default();
            fs::write(&op.path, content).map_err(|e| io_err(&op.path, e))?;
            mark_managed(&op.path, state);
        }
        FileOperationKind::CopyFile => {
            if let Some(src) = op.content.as_ref() {
                fs::copy(src, &op.path).map_err(|e| io_err(&op.path, e))?;
                mark_managed(&op.path, state);
            }
        }
        FileOperationKind::MergeJson => {
            let overlay_raw = op.content.clone().unwrap_or_default();
            let overlay: Value =
                serde_json::from_str(&overlay_raw).map_err(|e| SilencioError::Parse {
                    path: op.path.clone(),
                    message: e.to_string(),
                })?;
            let base: Value = if exists {
                let raw = fs::read_to_string(&op.path).map_err(|e| io_err(&op.path, e))?;
                serde_json::from_str(&raw).unwrap_or(Value::Object(Map::new()))
            } else {
                Value::Object(Map::new())
            };
            let merged = merge_json_value(base, overlay);
            if let Some(parent) = op.path.parent() {
                fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
            }
            let content = serde_json::to_string_pretty(&merged)
                .map_err(|e| SilencioError::State(e.to_string()))?;
            fs::write(&op.path, content).map_err(|e| io_err(&op.path, e))?;
            mark_managed(&op.path, state);
        }
        FileOperationKind::MergeToml => {
            let content = op.content.clone().unwrap_or_default();
            if let Some(parent) = op.path.parent() {
                fs::create_dir_all(parent).map_err(|e| io_err(parent, e))?;
            }
            fs::write(&op.path, content).map_err(|e| io_err(&op.path, e))?;
            mark_managed(&op.path, state);
        }
        FileOperationKind::DeleteManagedFile => {
            if crate::state::is_managed_file(&op.path, state) {
                fs::remove_file(&op.path).map_err(|e| io_err(&op.path, e))?;
                state.managed_files.retain(|p| p != &op.path);
            }
        }
    }

    report.applied.push(op.path.clone());
    Ok(())
}

pub fn refresh_registry(
    env: &Environment,
    state: &mut ProjectState,
    dry_run: bool,
) -> Result<ExecutionReport> {
    let roots = env.skill_search_roots();
    let skills = discover_skills(&roots)?;
    let fp = fingerprint(&skills);
    state.registry_fingerprint = Some(fp);

    let md_path = env.registry_dir().join("skill-registry.md");
    let json_path = env.registry_dir().join("skill-registry.json");
    let md = render_markdown(&skills);
    let json = render_json(&skills)?;

    let ops = vec![
        FileOperation::create_dir(env.registry_dir(), "ensure registry dir"),
        FileOperation::create_file(md_path, md, "refresh skill registry markdown"),
        FileOperation::create_file(json_path, json, "refresh skill registry json"),
    ];

    execute_operations(
        env,
        &ops,
        state,
        ExecuteOptions {
            dry_run,
            ..Default::default()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FileOperationKind;
    use tempfile::tempdir;

    #[test]
    fn dry_run_does_not_write() {
        let tmp = tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let env = Environment {
            home: root.join("home"),
            cwd: root.join("project"),
        };
        let mut state = ProjectState::default();
        let target = env.cwd.join("out.txt");
        let ops = vec![FileOperation::create_file(&target, "hello", "test")];
        let report = execute_operations(
            &env,
            &ops,
            &mut state,
            ExecuteOptions {
                dry_run: true,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(report.applied.len(), 1);
        assert!(!target.exists());
    }

    #[test]
    fn refuses_unmanaged_overwrite() {
        let tmp = tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let env = Environment {
            home: root.join("home"),
            cwd: root.clone(),
        };
        let target = root.join("user.txt");
        std::fs::write(&target, "user").unwrap();
        let mut state = ProjectState::default();
        let ops = vec![FileOperation {
            path: target.clone(),
            kind: FileOperationKind::UpdateFile,
            destructive: true,
            backup_required: true,
            content: Some("managed".into()),
            reason: "test".into(),
        }];
        let report = execute_operations(&env, &ops, &mut state, ExecuteOptions::default()).unwrap();
        assert_eq!(report.skipped, vec![target]);
    }

    #[test]
    fn merge_json_preserves_unmanaged_existing_file() {
        let tmp = tempdir().unwrap();
        let root = camino::Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
        let env = Environment {
            home: root.join("home"),
            cwd: root.clone(),
        };
        let target = root.join("mcp.json");
        std::fs::write(&target, r#"{"mcpServers":{"user":{"command":"a"}}}"#).unwrap();
        let mut state = ProjectState::default();
        let ops = vec![FileOperation {
            path: target.clone(),
            kind: FileOperationKind::MergeJson,
            destructive: false,
            backup_required: false,
            content: Some(r#"{"mcpServers":{"managed":{"command":"b"}}}"#.into()),
            reason: "test".into(),
        }];
        let report = execute_operations(&env, &ops, &mut state, ExecuteOptions::default()).unwrap();
        assert!(report.skipped.is_empty());
        let merged: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();
        assert!(merged["mcpServers"]["user"].is_object());
        assert!(merged["mcpServers"]["managed"].is_object());
    }
}
