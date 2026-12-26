# Task List: 231 - Automatic OCR Language/Script Detection & UI Selector

- [x] Author `specs/231-v016-ocr-auto-language-ui/spec.md` and `task.md`
- [x] TDD Red: Add failing unit tests for `"auto"` / `None` script discovery and `"auto"` parsing in `paperpilot-pdf/src/operations/ocr.rs`
- [x] TDD Green: Implement automatic script model discovery in `paperpilot-pdf/src/operations/ocr.rs` and verify `cargo test -p paperpilot-pdf --lib -j 4`
- [x] Desktop UI: Update `OperationsPanel.svelte` default `ocrLanguage` to `"auto"` and add discoverable multi-select / preset selector
- [x] Desktop UI: Update/verify `operationArgsBuilder.ts` and `operationArgsBuilder.test.ts` for `"auto"` handling
- [x] Local AI Review: Run read-only `research` subagent on `git diff` + `specs/231-v016-ocr-auto-language-ui/`
- [x] Fix any valid critical/high-impact findings and re-run `cargo test -p paperpilot-pdf --lib -j 4`
- [x] Update `task.md` checkboxes
