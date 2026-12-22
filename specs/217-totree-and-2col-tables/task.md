# Spec 217 Tasks

- [x] Author `specs/217-totree-and-2col-tables/spec.md` and `task.md`
- [x] TDD: Add failing unit/E2E tests for `to_tree.rs` (untitled bookmarks, BERT headings, ResNet table/footnote rejection, title cleaning)
- [x] TDD: Add failing unit/E2E tests for `table_coords.rs` (2-column prose false-positive rejection on `1810.04805.pdf`, `1512.03385.pdf`, `1409.0473.pdf` p13)
- [x] Implement pure-Rust fixes in `paperpilot-pdf/src/operations/to_tree.rs`
- [x] Implement pure-Rust fixes in `paperpilot-pdf/src/operations/table_coords.rs`
- [x] Real E2E: Build `paperpilot-cli` and run `to-tree` + `extract-tables` on all 6 arXiv PDFs + `make test-corpus`
- [x] Local AI Review: Run read-only `research` subagent on `git diff` + new files; fix valid critical/high-impact findings
- [x] Verify & Ship: Re-run `cargo test -j 4 -p paperpilot-pdf --lib` and `make test-corpus`, update `task.md`, commit, and push to `origin/release/v0.14.0`
