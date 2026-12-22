# Task 223: v0.15.0 Distribution & Security/Dependency Upgrades

- [ ] **Phase 1: Spec** — Author `spec.md` and `task.md`
- [ ] **Phase 2: TDD (Red)** — Verify baseline `cargo audit` / `cargo test` and `paperpilot-py` test suite before upgrades
- [ ] **Phase 3: TDD (Green)** — Upgrade `pyo3 0.24 -> 0.29` (`paperpilot-py`), `rsa 0.9.10 -> 0.10` (`paperpilot-pdf`), check `zip 9.x` / `libsql` compatibility, and add `cargo binstall` + `winget` manifest
- [ ] **Phase 4: Real E2E & Unit Tests** — Run `cargo test -j 4`, `paperpilot-py` tests, and validate `cargo publish --dry-run` / `winget` manifest schema
- [ ] **Phase 5: Local AI Review** — Run read-only `research` subagent on `git diff` + new files; fix valid critical/high-impact findings
- [ ] **Phase 6: Verify & Ship** — Re-run tests after final edit, update `task.md`, commit, and push
