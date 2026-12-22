# Spec 207 — Coordinate-Based `(x, y)` Span Table Detector (`table_coords.rs`)

## Goal
Add a pure-Rust, zero-new-dependency coordinate-based table detector (`paperpilot-pdf/src/operations/table_coords.rs`) built on `pdf_oxide::api::Pdf::extract_spans` to fix the 3 remaining Issue #428 edge cases that HTML table parsing misses:

1. **Borderless table detection (`2201.09044.pdf`, p9, Table 4)**:
   - Detect aligned multi-column text grids even without vertical/horizontal ruling lines.
2. **Model-names header row & `AvgRank` summary row (`2109.15103.pdf`, p7, Table 1)**:
   - Preserve the header row directly above the first numeric data row and trailing summary rows (e.g., `AvgRank`) within the same table column grid.
3. **Distinct per-table `bbox` separation (`2201.09044.pdf`, p10, Tables 5 & 6)**:
   - Split vertically stacked tables at caption boundaries (`Table N:`) and large vertical gaps so each table gets its own tight `bbox` and `bbox_citation`.

## Architecture
- Input: `&[u8]` PDF bytes + optional page filter (1-indexed page numbers).
- Span extraction: `pdf_oxide::api::Pdf::extract_spans(page_idx)`.
- Row clustering: group spans with overlapping/close `y` baselines (tolerance proportional to font height).
- Column clustering: detect consistent horizontal `x` column bands across consecutive rows using gap histograms / overlap clustering.
- Table boundary rules:
  - Minimum 2 columns and ≥ 2 aligned rows to qualify as a table.
  - Split at `"Table N:"` / `"Table N."` captions or vertical gaps exceeding `2.5 × median_row_height`.
  - Include header row immediately above the numeric body if its spans align with the column bands.
  - Include trailing summary rows (e.g. `AvgRank`, `Average`, `Mean`, `Total`) if aligned with the column bands.
- Output: `Vec<ExtractedTable>` with tight `bbox` (`[x0, y0, x1, y1]`) and `bbox_citation` (`{ page, x, y, w, h }`).

## Integration Strategy
- `table.rs` runs the existing HTML table extractor first (keeping 100% pass rate on existing benchmarks and tests).
- When a page has no HTML table, or when a known borderless/stacked gap is detected, `table_coords.rs` supplements or refines the extracted tables without regressing existing `table_extraction` benchmarks (`cell_exact_match == 1.0`, `cell_f1 == 1.0`).

## Constraints
- Pure Rust, **0 new dependencies**.
- Build/test with `CARGO_BUILD_JOBS=4` / `-j 4`.
- All existing `paperpilot-pdf` tests and `paperpilot-py/tests/test_issue428_tables.py` must continue to pass.
