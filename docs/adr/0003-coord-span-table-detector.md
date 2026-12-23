# ADR 0003: Coordinate-Based `(x, y)` Span Table Detector (`table_coords.rs`)

- **Status:** Accepted (v0.14.0 — Specs 207 & 208)
- **Context:** HTML table extraction handles simple ruled tables well, but struggles on academic/ML PDFs with borderless tables, multi-line model headers, trailing summary rows (e.g., `AvgRank`), and vertically stacked tables sharing a single page bounding box (Issue #428: `arXiv:2201.09044` p9/p10, `arXiv:2109.15103` p7).

## Decision
1. Add a pure-Rust, zero-new-dependency coordinate detector (`paperpilot-pdf/src/operations/table_coords.rs`) built on `pdf_oxide::api::Pdf::extract_spans`:
   - Clusters spans into rows by `y` baseline (`is_finite()` guarded) and merges adjacent intra-row spans.
   - Clusters column bands by `x` intervals while ignoring wide spanning intervals (`> 30%` of inferred page width).
   - Splits stacked tables at `Table N:` / `Table N.` captions and large vertical gaps.
   - Trims leading/trailing prose edge bands separated by a horizontal gutter (`>= 10pt`) to prevent side-column prose bleed into wrapped tables.
   - Computes tight `bbox` (`[x, y, w, h]`) and `bbox_citation` strictly from retained cells.
2. Wire **per-page** selection/refinement in `table.rs` (`extract_tables_document`):
   - Prefer `table_coords` on a page when HTML returns 0 tables, when `include_bbox=true` and HTML tables share identical/placeholder bboxes while `table_coords` returns distinct bboxes, when an HTML table looks degraded (data row promoted to header or prose-contaminated header), or when `table_coords` captures an `AvgRank` summary row HTML missed.
   - Gate identical-bbox replacement on `options.include_bbox` so `include_bbox=false` never replaces valid HTML tables due to placeholder bboxes.
3. **Single-parse caching within refinement (Spec 208):**
   - Within refinement, open `pdf_oxide::api::Pdf::from_bytes` **once** and cache `extract_spans` per page in a `HashMap<u32, Vec<TextSpan>>` (HTML conversion may open the PDF separately).
   - Pass cached spans directly to `table_coords::extract_tables_from_spans` and compute tight bboxes only for pages where HTML tables are retained.

## Consequences
- All 4 real Issue #428 CLI cases (`2201.09044.pdf` p9, p10, `9-10`; `2109.15103.pdf` p7) pass with clean headers, `AvgRank`, zero prose bleed, and distinct tight bboxes.
- Zero new crate dependencies; pure-Rust and WASM-compatible.
- `paperpilot-pdf --lib` passes **305/305** tests.
