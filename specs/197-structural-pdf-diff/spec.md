# Spec 197: Structural PDF Diff (`pdf_diff`)

## Overview

`pdf_diff` provides pure-Rust structural diffing between two PDF documents (`left` and `right` byte slices or file paths) at the page, paragraph, and line level. It produces a structured `PdfDiffResult` containing an `identical` flag, left/right page counts, per-page added/removed/unchanged line counts and hunks, and a human-readable unified-style diff summary.

Zero new external crate dependencies are required; it reuses `lopdf` text extraction and standard Rust (`std`) LCS / Myers-style line diffing.

## API Design

### Types

- `PdfDiffOptions`:
  - `ignore_whitespace: bool` (default: `false`) — trims leading/trailing whitespace and collapses internal runs of whitespace when comparing lines.
  - `ignore_case: bool` (default: `false`) — performs case-insensitive line comparison.
  - `context_lines: usize` (default: `3`) — number of unchanged context lines included around changes in `unified_diff`.
- `DiffHunk`:
  - `kind: DiffKind` (`Added`, `Removed`, `Unchanged`)
  - `line: String`
  - `left_line_no: Option<usize>` (1-indexed)
  - `right_line_no: Option<usize>` (1-indexed)
- `PageDiff`:
  - `page_number: u32` (1-indexed)
  - `added_lines: usize`
  - `removed_lines: usize`
  - `unchanged_lines: usize`
  - `hunks: Vec<DiffHunk>`
- `PdfDiffResult`:
  - `identical: bool`
  - `left_page_count: usize`
  - `right_page_count: usize`
  - `pages: Vec<PageDiff>`
  - `unified_diff: String`

### Functions

- `pdf_diff_bytes(left: &[u8], right: &[u8], options: &PdfDiffOptions) -> Result<PdfDiffResult, PdfError>`
- `pdf_diff_paths(left: &Path, right: &Path, options: &PdfDiffOptions) -> Result<PdfDiffResult, PdfError>`

## Behavior

1. Parse `left` and `right` PDFs via `lopdf::Document::load_mem`.
2. Extract per-page text for both documents using `extract_lopdf_pages_parallel`.
3. Iterate over `1..=max(left_page_count, right_page_count)`:
   - Split each page's text into lines (handling missing pages on either side as empty line lists).
   - Normalize lines according to `PdfDiffOptions` (`ignore_whitespace`, `ignore_case`) for comparison, while preserving original line text in `DiffHunk` and `unified_diff`.
   - Compute line-level Longest Common Subsequence (LCS) diff to produce `DiffHunk`s and `added_lines`, `removed_lines`, `unchanged_lines` counts.
4. Set `identical = left_page_count == right_page_count && pages.iter().all(|p| p.added_lines == 0 && p.removed_lines == 0)`.
5. Format `unified_diff` with `--- left` / `+++ right` headers and per-page `@@ Page N @@` sections showing `-` (removed), `+` (added), and ` ` (context) lines.
