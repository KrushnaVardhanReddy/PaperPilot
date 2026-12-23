# Task Checklist — Spec 213: Opt-in `extract_figures` Parity

- [x] Author `specs/213-extract-figures-parity/spec.md` and `task.md`
- [x] Core: add `to_markdown_with_full_options` and unit test in `paperpilot-pdf/src/operations/multiformat.rs`
- [x] CLI: add `--extract-figures` to `pdf-to-markdown`
- [x] MCP: add `extract_figures` to `pdf_to_markdown` and `document_to_markdown`
- [x] Python: add `extract_figures=False` to `to_markdown`, `document_to_markdown`, and `_paperpilot.pyi`
- [x] Desktop UI: add `extractFigures?: boolean` to `OperationContext`, `operationArgsBuilder.ts`, and `OperationsPanel.svelte`
- [x] Docs: update `to_markdown.md` and `pdf_to_markdown.md`
- [x] Verify: run `cargo test -j 4 -p paperpilot-pdf --lib -- multiformat` (7/7 passed)
- [x] Verify: run `cargo check -j 4 -p paperpilot-cli -p paperpilot-mcp -p paperpilot-py` (exit 0)
