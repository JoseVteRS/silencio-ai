use camino::Utf8PathBuf;
use silencio_ai_core::{
    adapter_for, build_install_plan, components::component_for, execute_operations, AgentAdapter,
    AgentKind, AgentPaths, ComponentKind, CursorAdapter, DetectionResult, Environment,
    ExecuteOptions, FileOperationKind, InstallPlan, InstallRequest, InstallTarget, Preset,
    ProjectState,
};
use std::fs;
use tempfile::tempdir;

fn test_env(root: &camino::Utf8Path) -> Environment {
    Environment {
        home: root.join("home"),
        cwd: root.to_path_buf(),
    }
}

fn test_request(agent: AgentKind, root: &camino::Utf8Path) -> InstallRequest {
    InstallRequest {
        target: InstallTarget {
            agent,
            project_root: root.to_path_buf(),
        },
        preset: Preset::Full,
        components: vec![],
        dry_run: false,
        allow_unmanaged_overwrite: false,
    }
}

#[test]
fn persona_plans_to_agent_config_dir() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Persona)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 1);
    assert!(ops[0].path.ends_with("persona.md"));
    assert!(ops[0].path.starts_with(env.home.join(".cursor")));
}

#[test]
fn persona_uses_project_override() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let override_dir = root.join(".ai").join("persona");
    fs::create_dir_all(&override_dir).unwrap();
    fs::write(override_dir.join("persona.md"), "custom persona").unwrap();

    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Persona)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops[0].content.as_deref(), Some("custom persona"));
}

#[test]
fn permissions_plans_with_backup_required() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Permissions)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 1);
    assert!(ops[0].path.ends_with("permissions.json"));
    assert!(ops[0].backup_required);
    assert!(ops[0].content.as_ref().unwrap().contains("managed_by"));
}

#[test]
fn memory_plans_to_project_ai_dir() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Memory)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 2);
    assert!(ops[0].path.ends_with("memory"));
    assert_eq!(
        ops[1].path,
        root.join(".ai").join("memory").join("PROJECT.md")
    );
}

#[test]
fn sdd_plans_to_commands_dir_for_cursor() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Sdd)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 9);
    let paths: Vec<_> = ops.iter().map(|op| op.path.to_string()).collect();
    assert!(paths.iter().any(|p| p.ends_with("explore.md")));
    assert!(paths.iter().any(|p| p.ends_with("sdd-init.md")));
    assert!(paths
        .iter()
        .any(|p| p.starts_with(&env.home.join(".cursor").join("commands").to_string())));
}

#[test]
fn sdd_falls_back_to_project_commands_for_claude() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = silencio_ai_core::ClaudeCodeAdapter;
    let request = test_request(AgentKind::ClaudeCode, &root);
    let ops = component_for(ComponentKind::Sdd)
        .plan(&env, &adapter, &request)
        .unwrap();
    let paths: Vec<_> = ops.iter().map(|op| op.path.to_string()).collect();
    assert!(paths.iter().any(|p| p.ends_with(".ai/commands/explore.md")));
}

#[test]
fn bundled_skills_install_on_empty_project() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Skills)
        .plan(&env, &adapter, &request)
        .unwrap();
    let paths: Vec<_> = ops.iter().map(|op| op.path.to_string()).collect();
    assert!(paths
        .iter()
        .any(|p| p.ends_with("skills/sdd-workflow/SKILL.md")));
    assert!(paths
        .iter()
        .any(|p| p.ends_with("skills/code-review/SKILL.md")));
}

#[test]
fn agents_plans_for_cursor() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Agents)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 2);
    assert!(ops[1].path.ends_with("orchestrator.md"));
    assert!(ops[1]
        .path
        .starts_with(env.home.join(".cursor").join("agents")));
}

#[test]
fn agents_plans_for_opencode_includes_primary_orchestrator() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = silencio_ai_core::OpenCodeAdapter;
    let request = test_request(AgentKind::OpenCode, &root);
    let ops = component_for(ComponentKind::Agents)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 3);
    let paths: Vec<_> = ops.iter().map(|op| op.path.to_string()).collect();
    assert!(paths
        .iter()
        .any(|p| p.ends_with("agent/silencio-orchestrator.md")));
    assert!(paths.iter().any(|p| p.ends_with("agent/orchestrator.md")));
    let silencio = ops
        .iter()
        .find(|op| op.path.ends_with("silencio-orchestrator.md"))
        .unwrap();
    assert!(silencio.content.as_ref().unwrap().contains("mode: primary"));
}

#[test]
fn agents_noop_for_unsupported_agent() {
    struct NoAgentsAdapter;

    impl AgentAdapter for NoAgentsAdapter {
        fn kind(&self) -> AgentKind {
            AgentKind::Codex
        }

        fn detect(&self, _env: &Environment) -> silencio_ai_core::Result<DetectionResult> {
            Ok(DetectionResult {
                agent: AgentKind::Codex,
                detected: false,
                config_dir: None,
                details: vec![],
            })
        }

        fn config_paths(&self, env: &Environment) -> AgentPaths {
            env.agent_paths(AgentKind::Codex)
        }

        fn plan_install(
            &self,
            _env: &Environment,
            _request: &InstallRequest,
        ) -> silencio_ai_core::Result<InstallPlan> {
            unimplemented!()
        }
    }

    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = NoAgentsAdapter;
    let request = test_request(AgentKind::Codex, &root);
    let ops = component_for(ComponentKind::Agents)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert!(ops.is_empty());
}

#[test]
fn full_preset_plans_new_components() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = adapter_for(AgentKind::Cursor).unwrap();
    let request = InstallRequest {
        target: InstallTarget {
            agent: AgentKind::Cursor,
            project_root: root.clone(),
        },
        preset: Preset::Full,
        components: Preset::Full.components(),
        dry_run: true,
        allow_unmanaged_overwrite: false,
    };
    let plan = build_install_plan(&env, adapter.as_ref(), &request).unwrap();
    let paths: Vec<_> = plan
        .operations
        .iter()
        .map(|op| op.path.to_string())
        .collect();
    assert!(paths.iter().any(|p| p.ends_with("persona.md")));
    assert!(paths.iter().any(|p| p.ends_with("permissions.json")));
    assert!(paths.iter().any(|p| p.ends_with("memory/PROJECT.md")));
    assert!(paths.iter().any(|p| p.ends_with("mcp.json")));
    assert!(paths.iter().any(|p| p.ends_with("orchestrator.md")));
    assert!(paths.iter().any(|p| p.ends_with("explore.md")));
    assert!(paths
        .iter()
        .any(|p| p.ends_with("skills/sdd-workflow/SKILL.md")));
}

#[test]
fn mcp_plans_merge_for_cursor() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = CursorAdapter;
    let request = test_request(AgentKind::Cursor, &root);
    let ops = component_for(ComponentKind::Mcp)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0].kind, FileOperationKind::MergeJson);
    assert_eq!(ops[0].path, env.home.join(".cursor").join("mcp.json"));
    assert!(ops[0].content.as_ref().unwrap().contains("mcpServers"));
    assert!(!ops[0].destructive);
    assert!(ops[0].backup_required);
}

#[test]
fn mcp_noop_for_unsupported_agent() {
    struct NoMcpAdapter;

    impl AgentAdapter for NoMcpAdapter {
        fn kind(&self) -> AgentKind {
            AgentKind::Codex
        }

        fn detect(&self, _env: &Environment) -> silencio_ai_core::Result<DetectionResult> {
            Ok(DetectionResult {
                agent: AgentKind::Codex,
                detected: false,
                config_dir: None,
                details: vec![],
            })
        }

        fn config_paths(&self, env: &Environment) -> AgentPaths {
            env.agent_paths(AgentKind::Codex)
        }

        fn plan_install(
            &self,
            _env: &Environment,
            _request: &InstallRequest,
        ) -> silencio_ai_core::Result<InstallPlan> {
            unimplemented!()
        }
    }

    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let adapter = NoMcpAdapter;
    let request = test_request(AgentKind::Codex, &root);
    let ops = component_for(ComponentKind::Mcp)
        .plan(&env, &adapter, &request)
        .unwrap();
    assert!(ops.is_empty());
}

#[test]
fn mcp_merge_preserves_user_servers() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    let cursor_dir = env.home.join(".cursor");
    fs::create_dir_all(&cursor_dir).unwrap();
    let mcp_path = cursor_dir.join("mcp.json");
    fs::write(
        &mcp_path,
        r#"{"mcpServers":{"user-server":{"command":"echo","args":["user"]}}}"#,
    )
    .unwrap();

    let adapter = CursorAdapter;
    let request = InstallRequest {
        target: InstallTarget {
            agent: AgentKind::Cursor,
            project_root: root,
        },
        preset: Preset::Full,
        components: vec![ComponentKind::Mcp],
        dry_run: false,
        allow_unmanaged_overwrite: false,
    };
    let plan = build_install_plan(&env, &adapter, &request).unwrap();
    let mut state = ProjectState::default();
    let report = execute_operations(
        &env,
        &plan.operations,
        &mut state,
        ExecuteOptions::default(),
    )
    .unwrap();
    assert_eq!(report.skipped.len(), 0);
    assert_eq!(report.applied.len(), 1);

    let merged: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&mcp_path).unwrap()).unwrap();
    assert!(merged["mcpServers"]["user-server"].is_object());
}

#[test]
fn permissions_skips_unmanaged_existing_file() {
    let tmp = tempdir().unwrap();
    let root = Utf8PathBuf::from_path_buf(tmp.path().to_path_buf()).unwrap();
    let env = test_env(&root);
    fs::create_dir_all(env.home.join(".cursor")).unwrap();
    let permissions = env.home.join(".cursor").join("permissions.json");
    fs::write(&permissions, r#"{"user": true}"#).unwrap();

    let adapter = CursorAdapter;
    let request = InstallRequest {
        target: InstallTarget {
            agent: AgentKind::Cursor,
            project_root: root,
        },
        preset: Preset::Full,
        components: vec![ComponentKind::Permissions],
        dry_run: false,
        allow_unmanaged_overwrite: false,
    };
    let plan = build_install_plan(&env, &adapter, &request).unwrap();
    let mut state = ProjectState::default();
    let report = execute_operations(
        &env,
        &plan.operations,
        &mut state,
        ExecuteOptions::default(),
    )
    .unwrap();
    assert_eq!(report.skipped, vec![permissions]);
    assert!(
        fs::read_to_string(env.home.join(".cursor").join("permissions.json"))
            .unwrap()
            .contains("user")
    );
}
