---
name: sdd-workflow
description: Use when starting or continuing Spec-Driven Development in a silencio-ai project.
version: 1.0.0
tags:
  - sdd
  - workflow
---

# SDD Workflow

Use this skill when the user wants structured development with explore → spec → design → tasks → apply → verify → archive.

## Steps

1. Run `/sdd-init` if `.ai/sdd/state.md` is missing.
2. Pick the phase matching the current goal.
3. Update `.ai/sdd/state.md` when changing phase.
4. Load phase commands from the agent commands directory.

## Commands

- `sdd-init`, `explore`, `spec`, `design`, `tasks`, `apply`, `verify`, `archive`
