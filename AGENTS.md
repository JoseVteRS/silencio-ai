# AGENTS.md

## Mission

An AI agent ecosystem configurator written in Rust. It installs, synchronizes, and maintains coding assistant configuration across different tools (Claude Code, OpenCode, Cursor, Codex, Windsurf, Gemini CLI).

It does not implement an LLM runtime. It manages: agent configs, skills, sub-agents, workflow commands, memory, MCP, presets, backups, local state, and the skill registry.

## Principles

- **Configuration over magic**: generate explicit, inspectable files.
- **Agents as adapters**: each tool has its adapter; tool-specific paths/formats live there.
- **Skills as source of truth**: a skill is a directory with a `SKILL.md`; do not rewrite unless asked.
- **Registry-first**: generate a local skill registry to discover skills without loading everything.
- **Safe by default**: dry-run, backups, idempotency, clear diff, no destructive overwrite.
- **Rust-first**: typed, testable code; use strong domain types.

## Structure

```txt
crates/
  silencio-ai-cli    # CLI (clap, anyhow, tracing). No business logic.
  silencio-ai-core   # Domain: detection, planning, install, registry, state, backups.
  silencio-ai-tui    # Optional UI (ratatui, crossterm).
assets/  skills/  docs/  tests/
```

## CLI Commands

```bash
silencio-ai init      # creates .ai/ and AGENTS.md
silencio-ai detect    # detects AI tools (read-only)
silencio-ai install   # installs components per agent/preset
silencio-ai sync      # syncs assets (idempotent)
silencio-ai registry refresh|inspect
silencio-ai backup list|restore
silencio-ai doctor    # validates installation health
silencio-ai update    # self-update from GitHub Releases (--dry-run, --force)
```

## Contracts

- **AgentAdapter**: `kind`, `detect`, `config_paths`, `plan_install`, `render_files`. Owns agent-specific details.
- **Component**: `kind`, `plan`. Produces file operations, does not write directly. Components: `skills`, `sdd`, `persona`, `mcp`, `permissions`, `commands`, `memory`, `registry`, `agents`.
- **OpenCode primary agent**: `silencio-orchestrator` (`mode: primary`) is installed to `~/.config/opencode/agent/` when the `agents` component runs.
- **FileOperation**: every write is planned before execution (create/update/copy/merge/delete). Includes path, type, whether destructive, whether backup is required, content, and reason.

## Write Safety

Resolve path → check existence → determine if managed → backup if needed → apply → update state → report. Never overwrite unmanaged files without confirmation. Mark generated files (`<!-- managed-by: silencio-ai-rs -->`); for JSON/TOML store ownership in state.

## Skills and Registry

A skill is a folder with a `SKILL.md` (frontmatter: name, description, version, tags). The scanner searches `./skills`, `./.ai/skills`, `./.claude/skills`, `./.cursor/skills`, and global equivalents. Local skills override global ones. Generate the registry in Markdown (for LLMs) and JSON (for tooling).

## Orchestration

Roles: `orchestrator`, `explorer`, `designer`, `implementer`, `reviewer`, `verifier`, `documenter`. The orchestrator stays thin. Delegate when: ≥4 files to read, ≥2 non-trivial files, or architecture/security/migration topics. Each mission includes: Mission, Context, Files, Skills, Constraints, Permission (`read_only`/`propose_only`/`edit_allowed`/`verify_only`), Expected output.

## Presets

- `minimal`: AGENTS.md + basic skills + registry.
- `developer`: + orchestration + commands.
- `full`: + MCP + persona + permissions + memory.
- `custom`: explicit selection.

## Local State

`~/.silencio-ai-rs/state.json` (global) and `.ai/state.json` (project). May include installed agents, managed files, last sync timestamp, backups, registry fingerprint, version, preset, and components. Do not store secrets.

## Quality

- Typed errors with `thiserror` in core; clear messages at the CLI boundary.
- Tests with `tempfile`/`insta` for: skill discovery, frontmatter parsing, registry generation, detection, planning, operation safety, backup/restore, JSON/TOML merge, idempotent sync.
- Commands: `cargo fmt`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all`.

## Boundaries

Do not: call LLM APIs, be a chat app, store API keys, run arbitrary scripts, require a specific agent, hide generated files, or depend on the network for core installation.

## Definition of Done

Has tests, is documented, is idempotent, works in a temp directory, has clear messages, does not overwrite unmanaged files, updates state, and supports dry-run.
