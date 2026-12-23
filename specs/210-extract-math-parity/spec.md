# Spec 210: Opt-in `extract_math` Parity Across Core, CLI, MCP, Python, Desktop UI, and Docs

## Summary
Wire the pure-Rust LaTeX formula extractor (`paperpilot_pdf::operations::math_latex::extract_equations_bytes`, Spec 209) behind an opt-in `extract_math` boolean flag (default `false`) across all `to_markdown` / `pdf_to_markdown` / `document_to_markdown` interfaces.

## Requirements
1. **Default-off invariance**: When `extract_math = false` (default everywhere), output must remain 100% byte-identical to existing behavior.
2. **Core (`paperpilot-pdf`)**:
   - Add `to_markdown_with_math_options(data, format_hint, include_bbox, extract_math)` in `paperpilot-pdf/src/operations/multiformat.rs`.
   - Keep `to_markdown_with_options(data, format_hint, include_bbox)` delegating with `extract_math = false`.
   - When `extract_math = true` on PDF input:
     - If `include_bbox = false`, append a `## Extracted Equations` Markdown section listing extracted LaTeX equations.
     - If `include_bbox = true`, include an `equations` JSON array alongside `markdown` and `bboxes`.
3. **CLI (`paperpilot-cli`)**:
   - Add `--extract-math` (default `false`) to `pdf-to-markdown` (and aliases).
4. **MCP (`paperpilot-mcp`)**:
   - Add `extract_math` (boolean, default `false`) to `pdf_to_markdown` and `document_to_markdown` schemas and handlers.
5. **Python (`paperpilot-py`)**:
   - Add `extract_math=False` to `to_markdown` and `document_to_markdown`, plus `.pyi` type stubs.
6. **Desktop UI (`apps/desktop`)**:
   - Add `extractMath?: boolean` to `OperationContext` and pass `extract_math: true` in `operationArgsBuilder.ts` when set.
7. **WASM (`paperpilot-wasm`)**:
   - Confirm whether `paperpilot-wasm` exposes `to_markdown` (no changes needed if not exposed).
8. **Docs (`apps/docs`)**:
   - Document `extract_math` / `--extract-math` in `apps/docs/src/content/docs/python/tools/to_markdown.md` and `apps/docs/src/content/docs/reference/tools/pdf_to_markdown.md`.
