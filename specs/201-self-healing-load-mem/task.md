# Task Checklist: 201 Self-Healing `load_mem`

- [x] Inspect `RepairOperation::load_document_resilient` in `paperpilot-pdf/src/operations/repair.rs`
- [x] Locate all `lopdf::Document::load_mem(` calls in `paperpilot-pdf/src/operations/`
- [x] **Red**: Add failing unit test(s) with corrupted PDF bytes (corrupted xref table)
- [x] **Green**: Replace production `lopdf::Document::load_mem(...)` calls in `paperpilot-pdf/src/operations/` with `RepairOperation::load_document_resilient(...)`
- [x] **Verify**:
  - [x] `cargo test -p paperpilot-pdf --lib -j 4` (295 passed; 4 pre-existing unrelated `conversion::tests::test_pdf_to_markdown*` failures)
  - [x] Real PDF fixture test mutated in-memory (`test_auto_rotate_heals_real_fixture_with_junk_prefix` passed)
  - [x] `cargo check -p paperpilot-pdf -j 4` (exit 0)
- [x] Update `PHASES.md` to mark Phase 6.0 Item 5 done
