# Spec 185: Optional Bounding-Box Citations (`bbox`)

## Overview
Add optional bounding-box citations (`bbox`: `{ page, x, y, w, h }` in PDF points) to existing document extraction tools:
- `to_tree` (`TreeNode.bbox: Option<BBox>`)
- `extract_tables` (`ExtractedTable.bbox_citation: Option<BBox>` or `BBox` alongside existing `[f32; 4]` `bbox` — backwards-compatible)
- `chunk_rag` (`DocumentChunk.bbox: Option<BBox>`)
- `to_markdown` (via `to_markdown_with_options` / JSON metadata when `include_bbox: true`)

No new tools are added. All changes are backwards-compatible by default (`include_bbox: false`, `Option<BBox>` omitted when `None` via `skip_serializing_if = "Option::is_none"`).

## Data Model
```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BBox {
    pub page: usize, // 1-indexed page number
    pub x: f32,      // left coordinate in PDF points
    pub y: f32,      // bottom/top coordinate in PDF points
    pub w: f32,      // width in PDF points
    pub h: f32,      // height in PDF points
}
```
Note: `f32` matches `paperpilot-pdf/src/operations/redact.rs::BoundingBox` and `paperpilot-pdf/src/operations/table.rs::ExtractedTable::bbox: [f32; 4]`.

## 5-Interface Parity
1. **Core (`paperpilot-pdf`)**:
   - `BBox` struct in `paperpilot_pdf::operations::to_tree` (or shared `bbox` module re-exported).
   - `ToTreeOptions.include_bbox: bool` (default `false`), `TreeNode.bbox: Option<BBox>`.
   - `TableExtractOptions.include_bbox: bool` (default `false`), `ExtractedTable.bbox_citation: Option<BBox>` (preserving existing `bbox: [f32; 4]`).
   - `ChunkOptions.include_bbox: bool` (default `false`), `DocumentChunk.bbox: Option<BBox>`.
   - `to_markdown_with_options(data, format_hint, include_bbox)` returning structured JSON metadata with `markdown` + `bboxes` when `include_bbox` is true, or plain markdown when false.
2. **CLI (`paperpilot-cli`)**:
   - `--include-bbox` flag on `to_tree` and `extract-tables`.
3. **MCP (`paperpilot-mcp`)**:
   - Optional `include_bbox` boolean parameter on `to_tree`, `pdf_extract_tables`, `pdf_chunk` / `chunk_rag`, and `pdf_to_markdown`.
4. **Python (`paperpilot-py`)**:
   - Optional `include_bbox: bool = False` keyword argument on `to_tree`, `to_tree_bytes`, `extract_tables`, `chunk_rag`, `chunk_rag_bytes`, `to_markdown`, `to_markdown_bytes`.
5. **WASM (`paperpilot-wasm`)**:
   - `include_bbox` supported in `ToTreeOptions` JSON for `to_tree` and options for `chunk_rag` / `to_markdown`.
