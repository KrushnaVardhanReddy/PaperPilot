# Task Checklist — Spec 210: Opt-in `extract_math` Parity

- [x] Author `specs/210-extract-math-parity/spec.md` and `task.md`
- [x] Core: add `to_markdown_with_math_options` in `paperpilot-pdf/src/operations/multiformat.rs`
- [x] CLI: add `--extract-math` to `pdf-to-markdown`
- [x] MCP: add `extract_math` to `pdf_to_markdown` and `document_to_markdown`
- [x] Python: add `extract_math=False` to `to_markdown`, `document_to_markdown`, and `_paperpilot.pyi`
- [x] Desktop UI: add `extractMath?: boolean` to `OperationContext` and `operationArgsBuilder.ts`
- [x] WASM: verify `to_markdown` exposure status (`paperpilot-wasm` does not expose `to_markdown`)
- [x] Docs: update `to_markdown.md` and `pdf_to_markdown.md`
- [x] Tests: add unit test in `paperpilot-pdf` on `tests/fixtures/math/1706.03762.pdf`
- [x] Verify: `cargo test -j 4 -p paperpilot-pdf --lib -- multiformat` (6/6 passed)
- [x] Verify: `cargo check -j 4 -p paperpilot-cli -p paperpilot-mcp -p paperpilot-py -p paperpilot-wasm` (passed)
