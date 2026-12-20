# Changelog

All notable changes to PaperPilot will be documented in this file.

## [v0.13.0] - Unreleased

### Added
- **Cross-page running header/footer frequency pass** (`Spec 195`): Automatically detects and filters repeating headers and footers across pages during layout analysis.
- **Multi-page Markdown table stitching** (`Spec 196`): Seamlessly stitches split tables across page boundaries into unified Markdown tables.
- **`compare --mode text`** (`Spec 197`): Added text-mode comparison (`pdf_diff_bytes`) producing line-level `unified_diff` output alongside visual comparison.
- **`pdf_ua_lint`** (`Spec 198`): Added PDF/UA-1 (ISO 14289-1) accessibility linter across CLI, MCP, and REST API.
- **`pdf_fingerprint`** (`Spec 199`): Added steganographic HMAC-SHA256 recipient fingerprinting to embed and extract invisible watermarks in PDFs.
- **Bounding-box citations (`include_bbox` / `--include-bbox`)** (`Spec 200`): Full `include_bbox` parity across Core, CLI (`pdf-to-markdown --include-bbox`, `to-tree --include-bbox`, `table --include-bbox`), MCP (`pdf_to_markdown`, `document_to_markdown`), REST Gateway (`handlers.rs`), Python SDK (`paperpilot-py`, defaulting to `include_bbox=False` and returning JSON when `True`), and Desktop UI (`operationArgsBuilder.ts`).
- **Automatic in-memory PDF healing** (`Spec 201`): Applied `RepairOperation::load_document_resilient` across the remaining 14 operations and `to_tree`.
- **Rich Web Studio sample gallery** (`Spec 202`): Added `Document`, `Invoice / Memo`, and `Fillable Form` sample pills in `DropZone.svelte`.
- **Interactive pre-download visual preview** (`Spec 203`): Added `VisualPreviewCanvas.svelte` providing Before/After canvas previews for Rotate, Watermark, Bates Numbering, and Redact.
- **Complex table reconstruction** (`Spec 204`): Added ragged row normalization, `colspan`/`rowspan` expansion, and multi-page header deduplication (accuracy benchmark Cell Exact-Match & F1: `1.0000`).

### Performance
- **Faster `extract_tables`**: Skips image extraction and encoding (~15.7× faster on image-heavy PDFs).
- **Faster `to_html`**: Uses fast PNG encoding (`CompressionType::Fast` / `FilterType::NoFilter`) and parallel `rayon` encoding on native targets.

### Testing
- **E2E Suite 4 & fixes**: Added `e2e_unmocked_suite4_missing_tools.spec.ts` covering all 11 missing MCP tools (101/101 passing), fixed 4 stale assertions/locators in Suites 1–2, and switched `pdf_merge` page count assertion in `top12_cleanroom_audit.rs` to dynamic calculation.

### Release
- Bumped all 15 workspace crates, Python packages, and MCP npm package to `0.13.0`.

### Fixed
- **Verso/recto running header filtering & column-break ordering** (`xycut.rs`): Improved XY-cut layout segmentation to filter alternating verso/recto running headers and preserve accurate column-break reading order.

---

## [v0.12.0] - 2026-12-17

### Added
- **Pluggable `OcrBackend` Trait** (`Spec 187`): Implemented `OcrBackend` trait with `OcrsBackend` default and `OcrOperationImpl::with_backend`.
- **Full PAdES / X.509 Cryptographic Signing & Verification** (`Spec 188`): Implemented `SigningConfig`, `SignatureVerificationResult`, `sign_pdf_bytes`, and `verify_signatures`.
