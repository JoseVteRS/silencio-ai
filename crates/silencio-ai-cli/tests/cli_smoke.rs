use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn init_creates_ai_layout() {
    let tmp = tempdir().unwrap();
    Command::cargo_bin("silencio-ai")
        .unwrap()
        .current_dir(tmp.path())
        .args(["init"])
        .assert()
        .success()
        .stdout(predicate::str::contains("init"));

    assert!(tmp.path().join(".ai/registry").is_dir());
    assert!(tmp.path().join(".ai/state.json").is_file());
}

#[test]
fn registry_refresh_writes_files() {
    let tmp = tempdir().unwrap();
    let skill_dir = tmp.path().join("skills/orchestration");
    fs::create_dir_all(&skill_dir).unwrap();
    fs::write(
        skill_dir.join("SKILL.md"),
        "---\nname: orchestration\ndescription: test skill\n---\n",
    )
    .unwrap();

    Command::cargo_bin("silencio-ai")
        .unwrap()
        .current_dir(tmp.path())
        .args(["registry", "refresh"])
        .assert()
        .success();

    assert!(tmp.path().join(".ai/registry/skill-registry.md").is_file());
    assert!(tmp
        .path()
        .join(".ai/registry/skill-registry.json")
        .is_file());
}

#[test]
fn detect_runs_read_only() {
    Command::cargo_bin("silencio-ai")
        .unwrap()
        .args(["detect"])
        .assert()
        .success()
        .stdout(predicate::str::contains("cursor"));
}

#[test]
fn install_full_dry_run_includes_new_components() {
    let tmp = tempdir().unwrap();
    fs::create_dir_all(tmp.path().join("skills/demo")).unwrap();
    fs::write(
        tmp.path().join("skills/demo/SKILL.md"),
        "---\nname: demo\ndescription: demo skill\n---\n",
    )
    .unwrap();

    Command::cargo_bin("silencio-ai")
        .unwrap()
        .current_dir(tmp.path())
        .args([
            "--dry-run",
            "install",
            "--agent",
            "cursor",
            "--preset",
            "full",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("persona.md"))
        .stdout(predicate::str::contains("permissions.json"))
        .stdout(predicate::str::contains("memory/PROJECT.md"))
        .stdout(predicate::str::contains("mcp.json"));
}
