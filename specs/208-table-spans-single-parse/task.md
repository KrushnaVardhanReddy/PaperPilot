# Spec 208 — Tasks

- [x] Author `specs/208-table-spans-single-parse/spec.md` and `task.md`.
- [x] Refactor `extract_tables_document` in `paperpilot-pdf/src/operations/table.rs` to open `pdf_oxide::api::Pdf::from_bytes` once and cache `extract_spans` per page.
- [x] Pass cached spans to `table_coords::extract_tables_from_spans` and compute tight bboxes only on retained HTML table pages.
- [x] Keep `table_coords::extract_tables_coords_bytes` public and unchanged.
- [x] Verify `cargo test -j 4 -p paperpilot-pdf --lib -- table`.
- [x] Run real CLI check on `tests/fixtures/issue428/2201.09044.pdf` pages 9-10 with `--include-bbox --format json`.
