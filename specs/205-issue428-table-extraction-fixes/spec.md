# Spec 205: Issue #428 Table Extraction Fixes

## Context
GitHub Issue #428 reports four table extraction bugs on real NeurIPS PDF fixtures:
- `tests/fixtures/issue428/2201.09044.pdf` (pages 9–10)
- `tests/fixtures/issue428/2109.15103.pdf` (page 7)

## Constraints
- Pure Rust, 0 new dependencies
- No breaking API or schema changes
- Existing unit tests and accuracy benchmark (`run_accuracy_benchmarks.py` = `1.0`) must continue to pass

## Requirements
1. **Tight `bbox` & `bbox_citation`**:
   - Compute the real union bounding box `[x, y, w, h]` from the page's text spans matching the extracted table's cells.
   - Populate `bbox_citation` when `include_bbox=true` and the bbox is non-placeholder with positive `w` and `h`.
2. **Split on Caption Rows & Unsquish Merged Numeric Cells (`2201.09044.pdf` p10)**:
   - When an extracted HTML table contains a row whose joined text starts with `"Table N:"` (case-insensitive, numeric `N`), split the table at that row and drop the caption row.
   - Unsquish merged numeric cells (e.g., `"86.46 86.30"`, `"77.525 86.44"`, `"1 1 1"`) when a consistent multi-token column layout exists across the table.
3. **Stitch Same-Page Consecutive Tables & Recover Adjacent Header/Summary Rows (`2109.15103.pdf` p7)**:
   - Stitch same-page consecutive tables with matching column counts when no caption/text separates them, without promoting data rows (like `activity`) into `headers`.
   - Recover missing adjacent model-names header rows and `AvgRank` summary rows from the page's spans/HTML directly adjacent to the table if they match the table's column count.
4. **Page 9 Borderless Table Fallback (`2201.09044.pdf` p9)**:
   - Inspect page 9's spans/HTML for Table 4 and add a clean coordinate-based/heuristic fallback if feasible without regressing existing tests.
