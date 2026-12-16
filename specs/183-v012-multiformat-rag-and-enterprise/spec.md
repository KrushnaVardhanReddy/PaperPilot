# Spec 183: `v0.12.0` — Multi-Format RAG Ingestion, Formula/Table Reconstruction, Streaming & Enterprise Signatures

## Metadata
- **Spec Number**: 183
- **Title**: `v0.12.0` — Unified Multi-Format Ingestion, LaTeX/Table Reconstruction, Streaming Generator & Enterprise Signatures
- **Branch**: `feature/v0.12.0`
- **Status**: ✅ Completed

---

## 1. Goals

1. **Task 1 (P0): Unified Multi-Format Ingestion (`to_markdown` & `chunk_rag`)**
   - Support **PDF, DOCX, PPTX, XLSX, HTML, EPUB** in `to_markdown` and `chunk_rag` via magic-byte auto-detection + optional explicit `format` parameter.
   - Implement in `paperpilot-pdf` with a unified `DocumentFormat` detector and format-specific extractors producing `DocAst` / Markdown / RAG chunks.
   - Expose in `paperpilot-py` (`src/lib.rs` + `paperpilot.pyi`, keeping `to_markdown(data, format=None)` and `chunk_rag(data, ...)` 100% backwards-compatible), `paperpilot-cli`, `paperpilot-mcp`, `paperpilot-gateway`, and `paperpilot-wasm` (where supported).
2. **Task 2 (P0): LaTeX Formula & Complex Table Reconstruction**
   - Reconstruct inline and display mathematical formulas into LaTeX (`$...$`, `$$...$$`) from PDF glyph/positioned-span heuristics and Office OMML/MathML.
   - Reconstruct complex tables (merged cells / `colspan` / `rowspan`, multi-line headers, borderless aligned columns) into clean GFM / HTML fallback tables.
3. [x] **Task 3 (P1): Streaming / Per-Page Generator API (`page_chunks=True`) in `paperpilot-py`**
   - Add `page_chunks=True` (and streaming iterator/generator support) to `paperpilot-py` so large documents can be processed page-by-page with bounded memory.
4. [x] **Task 4a (P1): AcroForm Read/Write**
   - Support AcroForm field reading and filling in `paperpilot-py` and `paperpilot-cli`.
5. [ ] **Task 4b (P1): Cryptographic Digital Signatures (PAdES / X.509)**
   - Support PAdES / X.509 cryptographic PDF signing and signature verification.

---

## 2. TDD Task Breakdown (Task 1 Focus)

### Phase A: `paperpilot-pdf` Multi-Format Ingestion
- [ ] **Task A1**: Add `DocumentFormat` enum (`Pdf`, `Docx`, `Pptx`, `Xlsx`, `Html`, `Epub`) and `detect_format(data: &[u8], format_hint: Option<&str>)` with magic-byte + ZIP-entry inspection (`word/document.xml`, `ppt/slides/`, `xl/workbook.xml`, `META-INF/container.xml`).
- [ ] **Task A2**: Implement format-to-Markdown / `DocAst` extractors for DOCX, PPTX, XLSX, HTML, EPUB in `paperpilot-pdf`.
- [ ] **Task A3**: Expose `to_markdown_bytes(data, format_hint)` and `chunk_rag_bytes(data, format_hint, max_tokens, overlap)` in `paperpilot-pdf` and add unit tests.

### Phase B: Bindings & Surface Parity
- [ ] **Task B1**: Update `paperpilot-py` (`src/lib.rs` + `python/paperpilot/_paperpilot.pyi` / `paperpilot.pyi`) keeping `to_markdown(data, format=None)` and `chunk_rag(data, ...)` 100% backwards-compatible.
- [ ] **Task B2**: Update `paperpilot-cli`, `paperpilot-mcp`, `paperpilot-gateway`, and `paperpilot-wasm` (where supported).

### Phase C: Tests & Verification
- [ ] **Task C1**: Add Rust unit tests in `paperpilot-pdf` and `paperpilot-mcp`.
- [ ] **Task C2**: Add Python `pytest` tests in `paperpilot-py/tests/test_multiformat.py`.
- [ ] **Task C3**: Add E2E / Desktop test specs in `tools/penta-interface-e2e/` / `apps/desktop/test/specs/`.
- [ ] **Task C4**: Run `make review-check`, `cargo test --offline -p paperpilot-pdf -j 4`, `cargo test --offline -p paperpilot-mcp --lib -j 4`, `PYTHONPATH=paperpilot-py/python pytest paperpilot-py/tests/ -v`, and `graphify-rs build`.

---

## 3. TDD Task Breakdown (Task 2: LaTeX Formula & Complex Table Reconstruction)

### Phase A: `paperpilot-pdf` Table & Formula Reconstruction
- [x] **Task 2A1**: Enhance `extract_tables` (`paperpilot-pdf/src/operations/table.rs`) with borderless / whitespace-aligned table extraction and merged-cell (`colspan` / `rowspan` or empty-span) handling.
- [x] **Task 2A2**: Implement LaTeX equation reconstruction (`$...$` / `$$...$$`) in `paperpilot-pdf` (`to_markdown` / `chunk_rag`) for math symbols (`∑`, `∫`, `α`, `β`, `≤`, `≥`, `≠`, `→`, `×`, `÷`, `√`, `∞`) and common equation patterns.

### Phase B: Tests & Verification
- [x] **Task 2B1**: Add Rust unit tests in `paperpilot-pdf` for borderless/merged-cell table extraction and LaTeX equation reconstruction.
- [x] **Task 2B2**: Add Python `pytest` tests in `paperpilot-py/tests/test_latex_and_tables.py`.
- [x] **Task 2B3**: Rebuild `_paperpilot` and run `cargo test --offline -p paperpilot-pdf -j 4`, `cargo test --offline -p paperpilot-mcp --lib -j 4`, `PYTHONPATH=paperpilot-py/python pytest paperpilot-py/tests/ -v`, and `make review-check`.
