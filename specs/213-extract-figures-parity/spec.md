# Spec 213: Opt-in `extract_figures` Parity Across Core, CLI, MCP, Python, Desktop UI, and Docs

## Summary
Wire the pure-Rust figure/caption pairing extractor (`paperpilot_pdf::operations::figure_captions::extract_figure_captions_bytes`, Spec 212) behind an opt-in `extract_figures` boolean flag (default `false`) across all `to_markdown` / `pdf_to_markdown` / `document_to_markdown` interfaces, matching the exact pattern of Spec 210 (`extract_math`) and Spec 211 (Desktop UI toggles).

## Requirements
1. **Default-off invariance**: When `extract_figures = false` (default everywhere), output must remain 100% byte-identical to existing behavior.
2. **Core (`paperpilot-pdf`)**:
   - Add `to_markdown_with_full_options(data, format_hint, include_bbox, extract_math, extract_figures)` in `paperpilot-pdf/src/operations/multiformat.rs`.
   - Keep `to_markdown_with_options` and `to_markdown_with_math_options` backward-compatible by delegating to `to_markdown_with_full_options`.
   - When `extract_figures = true` on PDF input:
     - Call `crate::operations::figure_captions::extract_figure_captions_bytes(data)?` (propagate errors with `?`).
     - If `include_bbox = false`, append a clean `## Figures` Markdown section (e.g., `- **Figure 1** (page 3): The Transformer - model architecture.`).
     - If `include_bbox = true`, include a `"figures": [...]` JSON array alongside `markdown`, `bboxes`, and (if enabled) `equations`.
   - Unit test verifying `extract_figures=true` on `tests/fixtures/math/1706.03762.pdf` finds Figure 1 & Figure 2 and `extract_figures=false` is byte-identical.
3. **CLI (`paperpilot-cli`)**:
   - Add `--extract-figures` (default `false`) to `pdf-to-markdown` (reject combining with `--pages` / `--split-pages`, matching `--include-bbox` / `--extract-math`).
4. **MCP (`paperpilot-mcp`)**:
   - Add `extract_figures` (boolean, default `false`) to `pdf_to_markdown` and `document_to_markdown` schemas and handlers (same `split_pages`/`pages` guard).
5. **Python (`paperpilot-py`)**:
   - Add `extract_figures=False` to `to_markdown` and `document_to_markdown` (raise `PyValueError` when combined with `pages`, matching `include_bbox`/`extract_math`). Update `_paperpilot.pyi`.
6. **Desktop UI (`apps/desktop`)**:
   - Add `extractFigures?: boolean` to `OperationContext` and forward `extract_figures: true` in `operationArgsBuilder.ts` when set (with `!splitPages && !markdownPages`).
   - Add `let extractFigures = $state(false);` checkbox (`Extract Figures & Captions`) inside `OperationsPanel.svelte` using the existing `markdownAdvancedDisabled` `$derived` mask in both single-file and batch contexts.
7. **Docs (`apps/docs`)**:
   - Document `extract_figures` / `--extract-figures` in `apps/docs/src/content/docs/python/tools/to_markdown.md` and `apps/docs/src/content/docs/reference/tools/pdf_to_markdown.md`.
