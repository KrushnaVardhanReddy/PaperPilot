# Spec 226: Multi-Page Book Running-Header Polish (`v0.15.0`)

## Problem
In multi-page book PDFs (`hongloumeng.pdf`, `kokoro.pdf`, `paradise-lost.pdf`, `postext.pdf`, `bioquimica-feduchi.pdf`), verso/recto running book titles and chapter headers can survive stripping when another element (such as a page folio) sits closer to the top/bottom page edge (`max_y0` / `min_y1`).

Currently, `detect_repeating_margin_headers_footers` in `paperpilot-pdf/src/operations/xycut.rs` detects `(pattern, in_top_edge, y_bucket)` across `>= 3` pages, but collapses the result to `HashSet<String>` (discarding `y_bucket`), and `order_page_spans_to_markdown_with_repeating` only strips lines that pass `is_edge_candidate` AND match `repeating_margin_patterns`. When a folio or other element sits closer to the edge on a page, `is_edge_candidate` returns `false` for the running header on that page, causing it to survive.

## Solution
1. Return `HashSet<(String, i32)>` (i.e. `(pattern, y_bucket)`) from `detect_repeating_margin_headers_footers`.
2. In `order_page_spans_to_markdown_with_repeating`, compute `y_bucket = (line.y0 / Y_BUCKET_PT).round() as i32` and strip any line whose `(normalize_digits(trimmed), y_bucket)` is in `repeating_margin_patterns`, without requiring `is_edge_candidate` to be true on that individual page.
3. Keep `is_edge_candidate` for standalone numeric page-number stripping (`is_standalone_page_num`) so body numbers are not stripped.
4. Because `y_bucket` is included in the key, body text at different Y-positions is not falsely stripped.

## Acceptance Criteria
- Unit tests in `paperpilot-pdf/src/operations/xycut.rs` verify `(pattern, y_bucket)` detection and stripping even when a folio sits closer to the edge, and verify body text at other Y-buckets is preserved.
- E2E tests in `paperpilot-pdf/tests/postext_headers_e2e.rs` verify surviving running headers are stripped across the target fixtures.
- `cargo test -j 4 -p paperpilot-pdf --lib`, `cargo test -j 4 -p paperpilot-pdf --test postext_headers_e2e`, and `make test-corpus` pass.
