# Task 216: Document-Geometry Repeating Header/Footer Stripping

- [x] Author `specs/216-postext-geometry-headers/spec.md` and `task.md`
- [x] **RED**: Write failing unit tests in `xycut.rs` and E2E test for Postext PDFs (`deep-sky.pdf`, `senales.pdf`)
- [x] **GREEN**: Implement data-driven geometry repeating header/footer detection in `xycut.rs` (no hardcoded `0.08`/`0.12` for repeating detection) + `normalize_digits` `*`/`_` stripping
- [x] **GREEN**: Fix `has_structured_md` bypass in `conversion.rs`
- [x] **E2E**: Build `paperpilot-cli` (`-j 4`) and run `pdf-to-markdown` on `deep-sky.pdf` and `senales.pdf`; verify `SEÑALES 2020 · HACIA UNA CONTAMINACIÓN CERO EN EUROPA` and `CIELO PROFUNDO` are stripped
- [x] **E2E**: Run `real_arxiv_corpus_e2e` and Postext E2E test
- [x] **Local AI Review**: Run read-only `research` subagent on `git diff` + new files; fix all valid critical/high-impact findings
- [x] **Verify & Ship**: Run `cargo test -j 4 -p paperpilot-pdf --lib` and E2E tests, update `task.md`, commit, and push to `origin/release/v0.14.0`
