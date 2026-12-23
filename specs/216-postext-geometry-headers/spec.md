# Spec 216: Document-Geometry Repeating Header/Footer Stripping

## Goal
Replace hardcoded `0.08` / `0.12` page-height margin percentage bands for repeating header/footer detection in `paperpilot-pdf/src/operations/xycut.rs` with a data-driven algorithm derived from the document's own geometry, and fix the `has_structured_md` bypass in `paperpilot-pdf/src/operations/conversion.rs` so repeating margin headers/footers are also stripped on pages containing Markdown headings, tables, lists, blockquotes, or code fences.

## Architecture & Design
1. **Data-Driven Geometry in `xycut.rs`**:
   - Instead of fixed `REPEATING_MARGIN_BAND = 0.12` (or `0.08`), detect repeating headers/footers from the document's own line geometry:
     - For each page, group spans into `TextLine`s.
     - Sort/identify the topmost lines (highest `y0` in PDF bottom-up coordinates) and bottommost lines (lowest `y1`) on each page, or bucket/cluster lines by their Y-coordinate (e.g. quantized to a small tolerance like 4pt) across `>= MIN_REPEATING_PAGES` (3) distinct pages.
     - Specifically, a repeating header/footer is a line whose normalized text (`normalize_digits`) appears at a consistent Y-position (within a small Y-bucket tolerance) on `>= 3` distinct pages, AND is among the topmost or bottommost lines on those pages (e.g., no other body content sits above a header or below a footer, or within the outermost edge of the page's content).
     - `normalize_digits` strips `*` and `_` emphasis markers so bold/italic folios like `**5**` normalize cleanly to `#` (or `5` -> `#`).
     - When filtering a page in `order_page_spans_to_markdown_with_repeating`, strip lines matching `repeating_margin_patterns` when they appear in the detected edge/Y-cluster (rather than a hardcoded `0.12` band).
2. **Fix `has_structured_md` Bypass in `conversion.rs`**:
   - In `paperpilot-pdf/src/operations/conversion.rs`, when `has_structured_md || xycut_md.is_empty()` selects `raw_page_md`, apply repeating-margin stripping to `raw_page_md` lines matching `repeating_margin_patterns` (using `normalize_digits(line.trim())`) so headers/footers like `SEÑALES 2020 · HACIA UNA CONTAMINACIÓN CERO EN EUROPA` and `CIELO PROFUNDO` are not left behind on pages with headings, lists, or tables.
3. **Verification**:
   - Unit tests in `xycut.rs` covering:
     - Geometry-based repeating header/footer detection without hardcoded `0.12` bands (e.g. headers/footers at >12% from page edge, or body text that happens to repeat).
     - `normalize_digits` stripping `*` and `_` emphasis markers.
   - Real E2E test for `tests/fixtures/postext/deep-sky.pdf` and `tests/fixtures/postext/senales.pdf`.
   - Regression check on `real_arxiv_corpus_e2e` and `paperpilot-pdf --lib`.

## Constraints
- Pure Rust, 0 new dependencies.
- Build/test with `-j 4` (8 GB RAM constraint).
- Do not commit `PR_review.txt` or `paperpilot-py/python/paperpilot/_paperpilot.abi3.so`.
