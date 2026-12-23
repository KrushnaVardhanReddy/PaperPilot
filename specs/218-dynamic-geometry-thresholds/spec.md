# Spec 218: Dynamic Geometry Thresholds

## Problem
Six hardcoded point/width thresholds in `paperpilot-pdf` assume standard US Letter / A4 geometry (~612x792pt, 10–12pt body text):
1. `table_coords.rs`:
   - `w > 180.0` for wide-row detection assumes a ~600pt page width.
   - `gap_threshold = (2.5 * median_row_h).max(18.0)` has an 18.0pt floor that is too large for dense 7–8pt tables.
2. `figure_captions.rs`:
   - `vertical_gap > 450.0` and `center_dist > 200.0` assume standard page height/width.
   - `(next.bbox.x0 - base_x0).abs() <= 120.0` and `horizontal_overlap > 10.0` assume standard page width and 10pt font.
3. `xycut.rs`:
   - `EDGE_PROXIMITY_PT = 24.0` assumes a ~792pt page height and ~12pt font.
   - `y_gap_threshold = (median_line_height(&lines) * 1.5).max(16.0)` has a 16.0pt floor that merges distinct paragraphs in dense 7–8pt layouts.

## Solution
Replace all 6 hardcoded thresholds with dynamic page/font geometry (zero new dependencies):
1. `table_coords.rs`:
   - Replace `w > 180.0` with `w > page_width * 0.30` (deriving `page_width` from page MediaBox or span extent).
   - Lower `gap_threshold` floor from `18.0` to `6.0`.
2. `figure_captions.rs`:
   - Replace `vertical_gap > 450.0` with `page_height * 0.55` and `center_dist > 200.0` with `page_width * 0.35`.
   - Replace `(next.bbox.x0 - base_x0).abs() <= 120.0` with `page_width * 0.20` and `horizontal_overlap > 10.0` with `base_font * 1.0`.
3. `xycut.rs`:
   - Replace fixed `EDGE_PROXIMITY_PT = 24.0` with per-page `(page_height * 0.03).max(median_font * 2.0)`.
   - Lower `y_gap_threshold` floor from `16.0` to `6.0`.

## Acceptance Criteria
- Unit tests cover non-standard page sizes (e.g., wide landscape / poster, dense 7–8pt layout).
- `cargo test -j 4 -p paperpilot-pdf --lib` passes.
- `make test-corpus` (`real_arxiv_corpus_e2e` + `postext_headers_e2e`) passes with zero regressions.
