<!-- managed-by: silencio-ai-rs -->

# SDD Verify

Validate implementation against spec and design.

## Permission

`verify_only`

## Goal

Run tests, lint, and manual checks. Report pass/fail with evidence.

## Checks

- Unit/integration tests for changed areas.
- `cargo fmt`, `clippy`, or project-equivalent commands.
- Acceptance criteria from spec.

## Output

Verification report: what passed, what failed, and follow-ups.
