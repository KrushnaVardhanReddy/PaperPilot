# Spec-TDD-LocalAIReview Process

For every feature or bug fix in PaperPilot, follow this exact loop before pushing:

1. **Spec (`specs/NNN-<slug>/`)**
   - Author `spec.md` (goal, architecture, constraints) and `task.md` (checklist).
2. **TDD (Red → Green)**
   - **RED**: Write failing unit/integration tests using real fixtures where applicable.
   - **GREEN**: Implement the minimal pure-Rust fix (0 new dependencies unless approved).
   - **E2E**: Run real CLI/SDK/UI output checks on the target fixtures (not just unit tests).
3. **Local AI Review**
   - Spawn a read-only reviewer subagent on `git diff` + new files (CodeRabbit-style: bugs, panics, `is_finite()`, edge cases, regressions, performance).
   - Fix all valid critical/high-impact findings and re-run tests.
4. **Verify & Ship**
   - Always pass `-j 4` (`CARGO_BUILD_JOBS=4`) for local Cargo builds/tests (8 GB RAM constraint).
   - Run the affected crate's full `--lib` suite before pushing (enforced locally by `.git/hooks/pre-push`).
   - Update `task.md` checkboxes, commit cleanly, and push.
