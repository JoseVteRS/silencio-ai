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
    assert!(tmp.path().join(".ai/sdd/README.md").is_file());
    assert!(tmp.path().join(".ai/sdd/state.md").is_file());
    assert!(tmp.path().join(".ai/memory/PROJECT.md").is_file());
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
fn install_developer_dry_run_on_empty_project() {
    let tmp = tempdir().unwrap();
    let home = tmp.path().join("home");
    fs::create_dir_all(home.join(".cursor")).unwrap();

    Command::cargo_bin("silencio-ai")
        .unwrap()
        .current_dir(tmp.path())
        .env("HOME", &home)
        .args(["--dry-run", "install", "--agent", "cursor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("orchestrator.md"))
        .stdout(predicate::str::contains("explore.md"))
        .stdout(predicate::str::contains("sdd-init.md"))
        .stdout(predicate::str::contains("sdd-workflow/SKILL.md"))
        .stdout(predicate::str::contains("code-review/SKILL.md"));
}

#[test]
fn install_full_dry_run_includes_new_components() {
    let tmp = tempdir().unwrap();
    let home = tmp.path().join("home");
    fs::create_dir_all(home.join(".cursor")).unwrap();

    Command::cargo_bin("silencio-ai")
        .unwrap()
        .current_dir(tmp.path())
        .env("HOME", &home)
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
        .stdout(predicate::str::contains("mcp.json"))
        .stdout(predicate::str::contains("orchestrator.md"))
        .stdout(predicate::str::contains("explore.md"))
        .stdout(predicate::str::contains("sdd-workflow/SKILL.md"));
}

#[test]
fn update_help_shows_flags() {
    Command::cargo_bin("silencio-ai")
        .unwrap()
        .args(["update", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("force"))
        .stdout(predicate::str::contains("GitHub"));
}

#[test]
fn update_force_flag_parses() {
    Command::cargo_bin("silencio-ai")
        .unwrap()
        .args(["update", "--force", "--dry-run"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Version actual"));
}
