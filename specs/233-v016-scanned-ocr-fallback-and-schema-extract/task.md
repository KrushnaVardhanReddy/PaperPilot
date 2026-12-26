# Task 233: Scanned-PDF OCR Fallback & Schema-Guided JSON Extraction

- [x] Author `specs/233-v016-scanned-ocr-fallback-and-schema-extract/spec.md` and `task.md`
- [x] TDD Red: Add failing unit tests for scanned-PDF OCR fallback detection & routing
- [x] TDD Red: Add failing unit tests for schema-guided JSON `extract` (types, nested/array, required, invalid schema)
- [x] Confirm Red with `cargo test -p paperpilot-pdf --lib -j 4`
- [x] Implement scanned-PDF OCR fallback in `paperpilot-pdf`
- [x] Implement `schema_extract` in `paperpilot-pdf`
- [x] Confirm Green with `cargo test -p paperpilot-pdf --lib -j 4`
- [x] Run Local AI Review (`research` subagent on `git diff` + spec) and fix any critical/high findings
- [x] Re-verify `cargo test -p paperpilot-pdf --lib -j 4` and update `task.md`
