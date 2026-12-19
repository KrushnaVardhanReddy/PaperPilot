# Spec 196: Multi-Page Table Stitching

## Overview
When converting a multi-page PDF to Markdown via `PdfToMarkdownOperation`, tables that span across a page break are emitted as separate Markdown tables at the end of page `N` and the start of page `N+1`. This feature stitches consecutive page-boundary Markdown tables into a single continuous Markdown table.

## Requirements
1. **Consecutive Page-Boundary Detection**:
   - Inspect adjacent pages `page N` and `page N+1` in `pages_md: &[String]`.
   - A merge is eligible only when `page N` ends with a Markdown table (ignoring trailing blank lines) AND `page N+1` starts with a Markdown table (ignoring leading blank lines), AND both tables have the exact same column count.
2. **Repeated Header Deduplication**:
   - If the table at the start of `page N+1` has a header row (first pipe-delimited row) that matches the header row of the table at the end of `page N` (normalized cell-by-cell or trimmed), deduplicate the repeated header row and its following separator row (`| --- | ... |`) from `page N+1`'s table, and append only its remaining data rows directly to `page N`'s table.
3. **No Repeated Header**:
   - If the table at the start of `page N+1` does not repeat `page N`'s header row (e.g., it starts directly with data rows, or has a different first row), append its rows directly to `page N`'s table without removing any rows.
   - Note: If `page N+1`'s table has a separator row immediately after a non-matching first row, it is treated as a normal row unless it is a repeated header + separator pair.
4. **Non-Merge Cases**:
   - Tables separated by non-table prose (e.g. paragraphs, headings, lists) at the end of `page N` or start of `page N+1` MUST NOT be merged.
   - Tables with different column counts MUST NOT be merged.
5. **Integration**:
   - Implement `stitch_multipage_markdown_tables(pages_md: &[String]) -> String` in `paperpilot-pdf/src/operations/conversion.rs` (or a helper module).
   - Wire `stitch_multipage_markdown_tables(&extracted_pages_vec)` into `PdfToMarkdownOperation::execute` when assembling `extracted_markdown`.
