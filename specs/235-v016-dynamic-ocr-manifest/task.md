# Task 235: Dynamic OCR Script Manifest & Configurable Base URL

- [x] Author `specs/235-v016-dynamic-ocr-manifest/spec.md` and `task.md`
- [x] Replace `rec_url` / `dict_url` in `ScriptModelPack` with `repo_dir` and add `resolve_model_base_url()`
- [x] Implement `ScriptManifest` (`script_manifest.json`, 7-day TTL, `PAPERPILOT_OFFLINE` support) in `script_models.rs`
- [x] Update `ocr.rs`, `ocr_setup.rs`, `cli.rs`, `commands/mod.rs` to use dynamic URLs and `--refresh` / `--clear-cache`
- [x] Add/update unit & E2E tests (`script_models.rs`, `multi_script_ocr_e2e.rs`, `cli.rs`)
- [x] Run `cargo test -p paperpilot-pdf --lib -j 4`, `cargo test -p paperpilot-pdf --test multi_script_ocr_e2e -j 4`, `cargo test -p paperpilot-cli --lib -j 4`
- [x] Run Local AI Review subagent and fix any valid critical/high findings
