# Changelog

All notable changes to PaperPilot will be documented in this file.

## [v0.13.0] - Unreleased

### Added
- **Cross-page running header/footer frequency pass** (`Spec 195`): Automatically detects and filters repeating headers and footers across pages during layout analysis.
- **Multi-page Markdown table stitching** (`Spec 196`): Seamlessly stitches split tables across page boundaries into unified Markdown tables.
- **`compare --mode text`** (`Spec 197`): Added text-mode comparison (`pdf_diff_bytes`) producing line-level `unified_diff` output alongside visual comparison.
- **`pdf_ua_lint`** (`Spec 198`): Added PDF/UA-1 (ISO 14289-1) accessibility linter across CLI, MCP, and REST API.
- **`pdf_fingerprint`** (`Spec 199`): Added steganographic HMAC-SHA256 recipient fingerprinting to embed and extract invisible watermarks in PDFs.
- **Bounding-box citations (`include_bbox` / `--include-bbox`)** (`Spec 200`): Added opt-in bounding-box metadata (`bbox: { page, x, y, w, h }`) for `to_markdown`, `document_to_markdown`, `extract_tables`, and `to_tree` (Python `include_bbox=False` default, returning JSON when `True`; CLI `to-tree --include-bbox` and `table --include-bbox`). Note: `pdf-to-markdown` CLI `--include-bbox` is not wired yet.

### Fixed
- **Verso/recto running header filtering & column-break ordering** (`xycut.rs`): Improved XY-cut layout segmentation to filter alternating verso/recto running headers and preserve accurate column-break reading order.

---

## [v0.12.0] - 2026-12-17

### Added
- **Pluggable `OcrBackend` Trait** (`Spec 187`): Implemented `OcrBackend` trait with `OcrsBackend` default and `OcrOperationImpl::with_backend`.
- **Full PAdES / X.509 Cryptographic Signing & Verification** (`Spec 188`): Implemented `SigningConfig`, `SignatureVerificationResult`, `sign_pdf_bytes`, and `verify_signatures`.
