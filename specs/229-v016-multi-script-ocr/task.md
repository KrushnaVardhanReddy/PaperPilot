# Task 229: Mixed-Language / Multi-Script OCR (`OcrsBackend`)

- [x] Author `spec.md` and `task.md`
- [x] Write failing unit tests for:
  - Language/script list parsing (`None`, `"en"`, `"en+zh"`, `"en, ja"`, whitespace/case normalization, deduplication)
  - Script-specific model filename resolution & fallback order
  - Overlapping `OcrWord` merge/deduplication across multiple script passes
- [x] Implement language parsing, per-script model resolution, engine caching, and multi-script word merging in `paperpilot-pdf/src/operations/ocr.rs`
- [x] Run `cargo test -p paperpilot-pdf --lib -j 4` (Green)
- [x] Run Local AI Review on `git diff` + new files
- [x] Verify & update `task.md`
