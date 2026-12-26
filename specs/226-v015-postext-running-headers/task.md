# Task 226: Multi-Page Book Running-Header Polish

- [x] Inspect `xycut.rs` and `postext_headers_e2e.rs`
- [x] Author `spec.md` and `task.md`
- [x] Add failing test(s) (Red) for surviving running headers when folio sits closer to edge
- [x] Implement `(pattern, y_bucket)` matching in `xycut.rs` (Green)
- [x] Verify with `cargo test -j 4 -p paperpilot-pdf --lib`, `cargo test -j 4 -p paperpilot-pdf --test postext_headers_e2e`, and `make test-corpus`
- [x] Run local AI review on `git diff` + new files and fix any critical/high findings
