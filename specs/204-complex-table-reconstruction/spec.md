# Spec 204 — Complex Table Reconstruction

## Problem Statement
`extract_tables` in `paperpilot-pdf/src/operations/table.rs` supports basic HTML table parsing with `colspan`/`rowspan` and borderless whitespace tables, but has gaps on complex tables:
1. **Ragged rows**: Trailing empty cells are popped during HTML table parsing, leaving `headers` and `data` rows with inconsistent lengths instead of normalizing all rows to the table's uniform column count (`cols`).
2. **Repeated header rows on multi-page tables**: When tables continue across consecutive pages with identical headers, they are emitted as separate tables with duplicated header rows rather than stitched with repeated header deduplication.
3. **Edge-case `colspan`/`rowspan` expansion**: Active `rowspan` slots and trailing empty slots need clean normalization to preserve column alignment across rows.

## Requirements
- Pure Rust, **0 new dependencies**.
- No breaking API or schema changes (`TableExtractOptions`, `ExtractedTable`, `TableExtractResult` unchanged).
- Keep default API/output format backward-compatible.
- Normalize ragged rows (both `headers` and every row in `data`) to uniform length `cols` by padding shorter rows with `""`.
- Deduplicate repeated header rows when stitching multi-page tables across consecutive pages with matching column counts and identical headers.
- Preserve and cover `colspan`/`rowspan` merged cell expansion in HTML table parsing.

## Non-Goals
- No new external crates or ML/vision models.
- No changes to Python bindings schema or JSON/CSV output keys.
