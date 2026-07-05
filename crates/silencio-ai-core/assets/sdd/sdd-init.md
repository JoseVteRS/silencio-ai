<!-- managed-by: silencio-ai-rs -->

# SDD Init

Initialize Spec-Driven Development context for this project.

## Permission

`read_only`

## Goal

Detect stack, testing capabilities, and prepare `.ai/sdd/state.md` before any phase.

## Steps

1. Read project root and existing `.ai/` layout.
2. Detect language, build tool, and test runner.
3. Write or update `.ai/sdd/state.md` with phase `init` and detected stack.
4. Recommend next phase: `explore` or `spec`.

## Output

Updated `.ai/sdd/state.md` and a short summary for the user.
