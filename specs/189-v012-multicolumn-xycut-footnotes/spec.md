# Spec 189: Multi-Column Reading Order (XY-Cut) & Page-Bottom Footnote Separation

## Context
Community feedback from Ignacio Ferro Picón highlighted two major PDF-to-Markdown layout issues on academic/multi-column papers:
1. **Multi-Column Reading Order**: Raw content-stream order or naive top-to-bottom sorting interleaves text across columns (e.g., reading line 1 of left column, then line 1 of right column, or emitting right column before left column).
2. **Page-Bottom Footnote Separation**: Footnotes at the bottom of a page (often smaller font size, separated by whitespace or a horizontal rule, or starting with a footnote marker) get spliced into the middle of the next column or paragraph.

## Requirements

### 1. Multi-Column Reading Order (Recursive XY-Cut)
- Operate on per-page positioned text blocks/lines (with `x`, `y`, `width`, `height`, `font_size`, `text`).
- **Line Grouping**: Group spans that share approximately the same baseline (`y` within a tolerance, e.g., `0.4 * font_size` or `3.0` pt) into logical lines, sorted left-to-right (`x`).
- **Recursive XY-Cut**:
  - Given a bounding region of lines/blocks:
    - **Horizontal Cut (Y-projection)** first or **Vertical Cut (X-projection)** when a clear vertical gutter exists across the region:
      - Specifically, check for horizontal whitespace bands (gaps in Y projection larger than a line-spacing threshold, e.g., `1.5 * median_line_height`) to split full-width headers/abstracts from multi-column bodies, or paragraphs vertically.
      - Check for vertical whitespace gutters (gaps in X projection wider than a column-gutter threshold, e.g., `>= 12.0` pt, where no line in the current region spans across the gutter) to split into left/right (or 3-column) sub-regions, ordering left-to-right.
    - Recurse on each sub-region until no further cuts can be made, then sort remaining lines top-to-bottom (descending `y` in PDF coordinates, or ascending `y` in top-down coordinates — matching the coordinate system).
- **Single-Column Compatibility**: Single-column pages have no vertical gutter, so they naturally preserve top-to-bottom reading order.

### 2. Page-Bottom Footnote Separation
- Detect page-bottom footnotes among the page's lines/blocks:
  - Located in the bottom region of the page (e.g., bottom 25% of page height / below main body).
  - Smaller font size than the page's median body font size (e.g., `< 0.88 * median_body_font_size`), OR starts with a footnote marker (e.g., `1 `, `2 `, `* `, `† `, `[1]`) in the bottom region.
- Separate detected footnote lines from the main body before/during column ordering so they are not interleaved into the middle of body columns.
- Emit separated footnotes cleanly at the end of the page's body text, separated by `---` and `**Footnotes:**` (or a clean footnote section).

### 3. Hardening Edge Cases
1. **3-Column & Mixed-Layout Pages**: Support 3-column layouts and mixed layouts (e.g., full-width title/abstract -> 2-column body -> full-width block -> 2-column conclusion).
2. **Multi-Line Footnotes & Varied Markers**: Support footnote markers such as `1.`, `[1]`, `*`, `†`, and keep wrapped continuation lines (2-3 lines) grouped with their footnote rather than separating them into distinct blocks or treating them as body text.
3. **Running Headers, Footers & Page Numbers**: Detect running headers, footers, and page numbers (e.g., `Page 3 of 12`, `CONFIDENTIAL`, as well as verso/recto running headers/footers that share a line with a page number such as `12  Magazine Title` or `Chapter 3  13`) at the very top/bottom of a page so they are not misclassified as footnotes or spliced into body paragraphs.
4. **Wide Spanning Tables/Lines**: A wide spanning row or table across multiple columns must not be split down the middle by XY-cut.
5. **Column-Break Ordering**: Prefer vertical column cuts over horizontal band splits when a clear column gutter exists across the region, so a line at a column break is not hoisted above the preceding paragraph.

## Verification
Unit tests in `paperpilot-pdf/src/operations/conversion.rs` (or a dedicated layout module):
1. Single-column PDF/blocks: unchanged top-to-bottom reading order.
2. Two-column PDF/blocks with interleaved or reversed content-stream order: left column emitted completely before right column.
3. Mixed layout: full-width title/abstract above a two-column body: title/abstract emitted first, then left column, then right column.
4. Page-bottom footnotes: footnotes in the bottom region with smaller font size / footnote markers are not spliced into the middle of the next column/paragraph, and are emitted at the end of the page's body text.
