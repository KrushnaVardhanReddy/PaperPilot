# Task Checklist — Spec 200: `bbox` Citations in `to_markdown` & `extract_tables`

> Follow **Spec-TDD (Red → Green → Verify)**: write failing tests before implementing each item, keep `CARGO_BUILD_JOBS=4`.

- [x] **T200.1 (Red — Unit Tests)**: Add failing unit tests in `paperpilot-pdf` for `to_markdown` and `extract_tables` with `include_bbox=true` (valid 1-indexed `page`, finite `x`, `y`, `width >= 0`, `height >= 0`) and `include_bbox=false` (byte-identical legacy output).
- [x] **T200.2 (Green — Core `paperpilot-pdf`)**: Thread `include_bbox: bool` through `to_markdown` / `extract_tables` and populate `bbox` from layout text spans.
- [x] **T200.3 (CLI & MCP)**: Add `--include-bbox` flag to `paperpilot-cli` and `include_bbox` parameter to `paperpilot-mcp` tool schemas.
- [x] **T200.4 (Python SDK)**: Expose `include_bbox=False` in `paperpilot-py/src/lib.rs` and update `paperpilot-py/python/paperpilot/_paperpilot.pyi`.
- [ ] **T200.5 (Real PDF E2E Tests)**: Add E2E tests against real PDF fixture(s) with text + tables asserting non-empty, in-bounds `bbox` coordinates via both CLI and Python bindings.
- [ ] **T200.6 (Verification & Gates)**:
  - [x] `cargo test -p paperpilot-pdf --lib -j 4` (2 new bbox tests pass; 4 pre-existing `test_pdf_to_markdown*` failures noted)
  - [x] `cargo test -p paperpilot-py -j 4` (8/8 pass)
  - [x] `make build-cli`
  - [ ] `make check`
  - [ ] `graphify-rs build .`
- [ ] **T200.7 (Docs & Close)**: Mark `bbox` item done in `PHASES.md` and commit.
