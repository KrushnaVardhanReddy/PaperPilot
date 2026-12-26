# Tasks: Spec 232 - Script-Specific OCR Model Setup

- [x] 1. Author `spec.md` and `task.md`
- [x] 2. Shared Script Model Registry in `paperpilot-pdf`
  - [x] Write failing unit tests for registry lookup, `--list` formatting, and `--language` parsing/validation
  - [x] Implement `script_models` module in `paperpilot-pdf`
  - [x] Verify `cargo test -p paperpilot-pdf --lib -j 4` passes
- [x] 3. CLI `ocr-setup` subcommand in `paperpilot-cli`
  - [x] Write failing CLI parsing & unit tests
  - [x] Implement `OcrSetup` command in `cli.rs` and `commands/ocr_setup.rs`
  - [x] Verify `cargo test -p paperpilot-cli --lib -j 4` passes
- [x] 4. Desktop UI (`apps/desktop`)
  - [x] Update `OcrModelDownloader.svelte` to list script model packs and support downloading
  - [x] Add/verify frontend tests
- [x] 5. Author `TESTING.md`
- [x] 6. Local AI Review (read-only `research` subagent) & fix any critical/high findings
- [x] 7. Final verification (`cargo test -p paperpilot-pdf --lib -j 4`, `cargo test -p paperpilot-cli --lib -j 4`) and update `task.md`
