# Task 234: On-Demand Script Model Auto-Download

- [x] Author `spec.md` and `task.md`
- [x] Write failing unit tests in `paperpilot-pdf/src/operations/ocr.rs` (Red)
- [x] Implement `ensure_script_model_downloaded` and wire into `OcrsBackend::run_with_script` (Green)
- [x] Run `cargo test -p paperpilot-pdf --lib -j 4` to verify Red -> Green
- [x] Run Local AI Review (`research` subagent) on `git diff` + `specs/234-v016-ocr-on-demand-download/`
- [x] Fix any valid critical/high-impact findings and re-run `cargo test -p paperpilot-pdf --lib -j 4`
