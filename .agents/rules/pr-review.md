---
trigger: manual
---

# Pre-Push PR Review Checklist

Run `make review-check` before pushing, and verify every item below against `git diff`:

- **Rust ↔ Python stub parity**: Every `#[pyfunction]` / `#[pymethods]` signature, parameter name, type, and default value in `paperpilot-py/src/lib.rs` matches `paperpilot-py/paperpilot.pyi`.
- **Exact return format assertions**: Tests assert exact return types/shapes (e.g., dict keys, list/tuple structure, JSON string vs parsed object) rather than loose truthiness.
- **Overwrite safety**: File-writing functions and CLI/SDK helpers do not silently clobber existing files unless an explicit `overwrite` / `force` flag is set.
- **No unrequested deletions**: Confirm `git status` and `git diff --stat` contain no unintended deletions (such as `paperpilot-wasm/pkg` or unrelated generated/tracked assets).
- **Static checks clean**:
  - `cargo clippy --offline -p paperpilot-py -j 4 -- -D warnings` passes with zero warnings.
  - `mypy` (or `python3 -m py_compile` fallback) passes on `paperpilot-py/paperpilot.pyi` and `paperpilot-py/python/`.
  - `npm --prefix packages/obsidian-paperpilot run typecheck` (`tsc`) passes with zero errors.
