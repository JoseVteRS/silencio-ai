<!-- managed-by: silencio-ai-rs -->

# SDD Apply

Implement approved tasks only.

## Permission

`edit_allowed`

## Goal

Execute the task list with minimal scope. One writer thread; delegate when needed.

## Rules

- Do not expand scope beyond approved tasks.
- Prefer small commits aligned with tasks.
- Never overwrite unmanaged files without confirmation.

## Output

Code changes, brief changelog, and pointers to tests run.
