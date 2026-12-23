# Spec 208 — Single-Parse `pdf_oxide` / `extract_spans` Cache in `table.rs`

## Goal
Avoid double-parsing the PDF with `pdf_oxide::api::Pdf::from_bytes` and double-extracting spans during `extract_tables_document`:

1. Open `pdf_oxide::api::Pdf::from_bytes` **once** inside `extract_tables_document` (instead of once in `populate_tight_bboxes` and a second time inside `table_coords::extract_tables_coords_bytes`).
2. Cache `pdf.extract_spans(page_idx)` per page in a `HashMap<u32, Vec<pdf_oxide::layout::TextSpan>>`.
3. Pass cached spans to `table_coords::extract_tables_from_spans` for each selected page.
4. Only run `compute_table_bbox_from_spans` on pages where HTML tables are retained (skipping wasted bbox computation on pages replaced by coordinate-based tables).
5. Keep `table_coords::extract_tables_coords_bytes` public for existing unit tests and callers.

## Constraints
- Pure Rust, **0 new dependencies**.
- No behavioral regressions in `paperpilot-pdf --lib -- table` or CLI `extract-tables`.
- Build/test with `-j 4`.
