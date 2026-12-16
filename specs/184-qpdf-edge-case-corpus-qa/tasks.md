# Tasks: 184 QPDF Edge-Case Corpus QA

- [x] Sparse-clone `qpdf/qpdf` and copy 20 diverse edge-case PDFs (112 KB) to `paperpilot-pdf/tests/fixtures/qpdf/`
- [x] Create `paperpilot-py/tests/test_qpdf_corpus.py` covering 25 `paperpilot` tools across all 20 fixtures (500 tool×PDF cases)
- [x] Add differential tests comparing `paperpilot.info_bytes()` vs `qpdf --show-npages` and `paperpilot.validate()` vs `qpdf --check`
- [x] Run regression suite (`519 passed in 1.65s`, 0 panics/segfaults)
- [x] Fix `object-stream-length-loop.pdf` SIGSEGV (added `RepairOperation::has_objstm_indirect_length` guard in `repair.rs`, `to_tree.rs`, `pdf_extract_patterns.rs`, `pii.rs`, `pdf_dedup_streams.rs`, `sanitize.rs`)
