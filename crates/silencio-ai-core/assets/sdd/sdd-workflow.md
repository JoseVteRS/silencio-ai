<!-- managed-by: silencio-ai-rs -->

# SDD Workflow

Spec-Driven Development workflow for structured changes.

## Steps

1. **Explore** — read existing code; do not edit.
2. **Spec** — define requirements and acceptance criteria.
3. **Design** — produce a technical plan; do not edit.
4. **Tasks** — break the plan into reviewable work units.
5. **Apply** — implement approved changes only.
6. **Verify** — run tests, clippy, and manual checks.
7. **Archive** — document decisions and close the loop.

## Rules

- Each phase has a clear permission level.
- Do not skip verify for non-trivial changes.
- Keep commits small and reviewable.
