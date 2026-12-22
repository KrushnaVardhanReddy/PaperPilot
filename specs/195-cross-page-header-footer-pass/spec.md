# Spec 195: Cross-Page Running Header/Footer Frequency Pass

## Problem Statement

Single-page layout analysis cannot reliably distinguish running headers and footers from legitimate top-of-page headings or bottom-of-page footnotes when they use single-space formatting (e.g., alternating verso/recto headers like `"12 Magazine Title"` on even pages and `"Chapter 3 13"` on odd pages). Without cross-page context, these running headers/footers leak into extracted Markdown.

## Requirements

1. **Digit-Normalized Frequency Pass**:
   - Normalize all digit sequences (`\d+` -> `#`) in candidate top-margin and bottom-margin lines across all pages of a document.
   - Group/count occurrences by normalized text across distinct pages (within the top or bottom margin band).

2. **Threshold & Classification**:
   - Any normalized line appearing in the top or bottom margin on `>= 3` distinct pages is classified as a running header/footer and stripped from the extracted output.
   - Alternating verso/recto headers (e.g., `"12 Magazine Title"` -> `"# Magazine Title"` on pages 2, 4, 6; `"Chapter 3 13"` -> `"Chapter # #"` on pages 1, 3, 5) are each normalized and independently detected when they appear on `>= 3` pages.

3. **Preservation Guarantees**:
   - Documents with `< 3` pages (e.g., single-page or 2-page documents) must not strip lines via this cross-page frequency pass.
   - Non-repeating body lines and footnote lines must be preserved.

## Design

- Add a document-level helper `detect_repeating_margin_headers_footers(pages_spans: &[Vec<Span>]) -> HashSet<String>` in `paperpilot-pdf/src/operations/xycut.rs` that:
  1. Returns an empty `HashSet` if `pages_spans.len() < 3`.
  2. For each page, groups spans into lines, identifies lines in the top margin or bottom margin, normalizes digits (`\d+` -> `#`), and tracks the set of distinct page indices where each normalized line appears.
  3. Returns the set of normalized line strings appearing on `>= 3` distinct pages.
- Wire this set into the multi-page Markdown extraction path so that any top/bottom margin line whose normalized text is in the repeating set is stripped.
