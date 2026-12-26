# Tasks: Spec 230 — Wire `language` for OCR Through All Interfaces

- [x] **1. Spec**: Author `spec.md` and `task.md`.
- [x] **2. TDD (Red)**:
  - [x] Add failing CLI parsing/handler tests in `paperpilot-cli` for `extract ocr --language` and `ocr-image --language`.
  - [x] Add failing frontend tests in `apps/desktop/src/lib/services/operationArgsBuilder.test.ts` for `ocr`, `pdf_ocr`, and `ocr-image` `language` arg.
- [x] **3. TDD (Green)**:
  - [x] Wire `--language` in `paperpilot-cli/src/cli.rs`, `commands/mod.rs`, `commands/group_c.rs`, `commands/ocr_image.rs`, and `commands/ask.rs`.
  - [x] Wire `ocrLanguage` in `apps/desktop/src/lib/services/operationArgsBuilder.ts` and `apps/desktop/src/lib/components/layout/OperationsPanel.svelte`.
  - [x] Run `cargo test -p paperpilot-cli --lib -j 4` and `apps/desktop` unit tests.
- [x] **4. Local AI Review**:
  - [x] Run read-only `research` subagent on `git diff` + `specs/230-v016-ocr-language-interfaces/`.
  - [x] Fix any valid critical/high-impact findings (none found).
- [x] **5. Verify**:
  - [x] Re-run affected tests after fixes.
  - [x] Update `task.md` checkboxes.
