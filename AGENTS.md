# AGENTS.md

## Mandatory Development Process: Spec-TDD-LocalAIReview

Every feature or bug fix in PaperPilot follows this loop before pushing (full rule: [.agents/rules/spec-tdd-review.md](.agents/rules/spec-tdd-review.md)):

1. **Spec (`specs/NNN-<slug>/`)** — Author `spec.md` and `task.md`.
2. **TDD (Red → Green → Real E2E)** — Failing tests first → minimal pure-Rust fix → real CLI/SDK/UI E2E check on actual fixtures.
3. **Local AI Review** — Run a read-only reviewer subagent on `git diff` + new files; fix all valid critical/high-impact findings.
4. **Verify & Ship** — Build/test with `-j 4` (8 GB RAM), run affected crate `--lib` tests (also enforced by `.git/hooks/pre-push`), update `task.md`, commit, and push.
