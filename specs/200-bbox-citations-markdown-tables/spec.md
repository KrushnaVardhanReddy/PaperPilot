# Spec 200: Bounding-Box (`bbox`) Citations in `to_markdown` & `extract_tables`

## Status
- **Status**: Draft (Ready for Spec-TDD Agent)
- **Phase**: Phase 6.4 (`v0.12.0+` / `v0.13.x`)
- **Depends On**: Existing `include_bbox` pattern in `to_tree` (`paperpilot-py/src/lib.rs`) and `BoundingBox` in `paperpilot-pdf/src/operations/redact.rs`

## Goal
Add optional bounding-box citations (`bbox`: `{ page, x, y, width, height }` in PDF points) to:
1. `to_markdown` (and `to_markdown_pages` / `document_to_markdown`)
2. `extract_tables` (table-level and cell/row-level when available)

So AI/RAG applications can highlight the exact source paragraph or table cell in a PDF viewer without hallucinated citations.

## Requirements (FR)
- **FR-200.1 (Opt-in flag)**: Both `to_markdown` and `extract_tables` MUST accept an opt-in `include_bbox: bool` parameter (default `false`) so existing output formats and callers remain 100% backward-compatible.
- **FR-200.2 (Coordinate system)**: `bbox` coordinates MUST be reported in standard PDF point coordinates (`page` 1-indexed, `x`, `y`, `width`, `height` as finite `f32`/`f64` values with `width >= 0`, `height >= 0`).
- **FR-200.3 (`to_markdown` citations)**: When `include_bbox=true`, return structured citation metadata alongside Markdown blocks (either in JSON mode / page chunk dict `blocks: [{ text, bbox }]` or structured return object) without breaking default plain-string `to_markdown` output.
- **FR-200.4 (`extract_tables` citations)**: When `include_bbox=true`, each extracted table JSON object MUST include a `bbox` object covering the table bounds, and each cell SHOULD include its `bbox` when derivable from layout spans.
- **FR-200.5 (Interface parity)**: Expose `include_bbox` consistently across:
  - `paperpilot-pdf` core library
  - `paperpilot-cli` (`--include-bbox`)
  - `paperpilot-mcp` tool schema
  - `paperpilot-py` (`include_bbox=False`)
  - `paperpilot.pyi` type stubs

## Non-Functional Requirements (NFR)
- **NFR-200.1 (Zero regression)**: Default calls (`include_bbox=false`) MUST produce byte-identical output to existing behavior.
- **NFR-200.2 (8 GB RAM build cap)**: All `cargo` commands MUST respect `CARGO_BUILD_JOBS=4` (`-j 4`).
- **NFR-200.3 (No panics)**: Missing/malformed content streams MUST degrade gracefully (omit `bbox` or return `None`) without panicking.

## Testing Strategy (Spec-TDD: Red → Green → Verify)
1. **Unit Tests (`paperpilot-pdf` & `paperpilot-py`)**:
   - Write failing unit tests first verifying `include_bbox=false` preserves legacy output and `include_bbox=true` emits valid `(page, x, y, width, height)` with finite non-negative dimensions.
   - Verify `extract_tables(..., include_bbox=true)` emits table `bbox` covering its constituent text spans.
2. **Real PDF E2E Tests**:
   - Test against real multi-page / tabular PDF fixtures in the repo (`tests/` / `fixtures/`).
   - Verify CLI (`./target/debug/paperpilot ... --include-bbox`) emits valid JSON containing `bbox` fields.
3. **Makefile Gates**:
   - `make build-cli`
   - `cargo test -p paperpilot-pdf --lib -j 4`
   - `cargo test -p paperpilot-py -j 4`
   - `make test-e2e-all-90` (or the relevant suite target if scoped)
   - `make check`
