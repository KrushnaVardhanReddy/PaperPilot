# Task 219: v0.14.0 QA Polish

- [ ] **Phase 1: Spec** — Author `spec.md` and `task.md`
- [ ] **Phase 2: TDD (Red)** — Add failing assertions to `paperpilot-pdf/tests/real_arxiv_corpus_e2e.rs`, `paperpilot-pdf/tests/postext_headers_e2e.rs`, and unit tests
- [ ] **Phase 3: TDD (Green)** — Implement pure-Rust fixes in `math_latex.rs`, `figure_captions.rs`, `xycut.rs`, and `conversion.rs`
- [ ] **Phase 4: Real E2E & Unit Tests** — Run `cargo test -j 4 -p paperpilot-pdf --lib` and `make test-corpus`
- [ ] **Phase 5: Local AI Review** — Run read-only `research` subagent on `git diff` + new files; fix valid critical/high-impact findings
- [ ] **Phase 6: Verify & Ship** — Re-run tests after final edit, update `task.md`, commit, and push to `origin/release/v0.14.0`
