# Task 220: v0.15.0 RAG Power-Ups — Page-Aware `extract_math` & `extract_figures` + Lightweight `to_tree` Counts

- [ ] **Phase 1: Spec** — Author `spec.md` and `task.md`
- [ ] **Phase 2: TDD (Red)** — Add failing unit & E2E tests for `pages` filtering in `extract_math`/`extract_figures`, `pages` + `split_pages` together, and `to_tree` node counts (`equation_count`, `table_count`, `figure_count`)
- [ ] **Phase 3: TDD (Green)** — Implement `pages: Option<&[u32]>` in `figure_captions.rs`, wire `pages` through `multiformat.rs`/CLI/MCP/Python, lift `pages`/`split_pages` guard, and add optional counts to `to_tree`
- [ ] **Phase 4: Real E2E & Unit Tests** — Run `cargo test -j 4 -p paperpilot-pdf --lib`, CLI/MCP/Python tests on real multi-page PDF fixtures
- [ ] **Phase 5: Local AI Review** — Run read-only `research` subagent on `git diff` + new files; fix valid critical/high-impact findings
- [ ] **Phase 6: Verify & Ship** — Re-run tests after final edit, update `task.md`, commit, and push
