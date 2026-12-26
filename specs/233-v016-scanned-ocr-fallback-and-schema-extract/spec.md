# Spec 233: Scanned-PDF OCR Fallback & Schema-Guided JSON Extraction

## Overview

This specification defines two capabilities in `paperpilot-pdf`:
1. **Scanned-PDF OCR Fallback**: Automatic detection of image-only or low-text-density PDFs during text/markdown extraction, routing them through `OcrsBackend` (or a custom `OcrBackend`) when native text extraction yields empty or near-empty text.
2. **Schema-Guided JSON `extract` API**: Deterministic, local (no network calls) extraction of structured JSON conforming to a user-provided JSON Schema from extracted document text or elements.

## 1. Scanned-PDF OCR Fallback

### Detection
- A page or document is considered scanned / low-text-density when native text extraction yields fewer than `min_chars_per_page` non-whitespace characters (default: `20`).
- Helper `needs_ocr_fallback(pages_text: &[String], min_chars_per_page: usize) -> bool` returns `true` if `pages_text` is empty or all pages have fewer than `min_chars_per_page` non-whitespace characters (or per-page detection for mixed documents).

### Configuration & Routing
- `OcrFallbackOptions`:
  - `enabled: bool` (default: `true`)
  - `min_chars_per_page: usize` (default: `20`)
  - `dpi: u32` (default: `150`)
  - `language: Option<String>` (default: `None` -> `"eng"`)
- `OcrFallbackResult`:
  - `pages: Vec<String>`
  - `used_ocr: bool`
  - `ocr_pages: Vec<u32>` (1-indexed page numbers that were OCR'd)
- `extract_text_with_ocr_fallback_bytes(input_bytes: &[u8], pages: Option<&[u32]>, options: &OcrFallbackOptions, backend: Option<&dyn OcrBackend>) -> OperationResult<OcrFallbackResult>` (under `#[cfg(feature = "ocr")]`).
  - Runs native extraction (`run_extract_text_bytes`).
  - If `options.enabled` and any target page has fewer than `options.min_chars_per_page` non-whitespace chars, routes those pages (or the document) through `backend` (defaulting to `OcrsBackend::new()?` on non-wasm32).
  - Returns `OcrFallbackResult` with merged page text and `used_ocr` / `ocr_pages` metadata.

## 2. Schema-Guided JSON `extract` API

### Module & Exports
- New module `paperpilot-pdf::operations::schema_extract`, re-exported from `paperpilot-pdf`.
- Core types:
  - `SchemaExtractOptions`:
    - `strict_required: bool` (default: `true`) — return an error if a `required` field cannot be extracted.
  - `SchemaExtractResult`:
    - `data: serde_json::Value` — extracted JSON object conforming to the schema.
    - `warnings: Vec<String>` — non-fatal extraction notes.
- Core functions:
  - `schema_extract(text: &str, schema: &serde_json::Value, options: &SchemaExtractOptions) -> OperationResult<SchemaExtractResult>`
  - `schema_extract_pdf_bytes(input_bytes: &[u8], schema: &serde_json::Value, options: &SchemaExtractOptions) -> OperationResult<SchemaExtractResult>`

### Schema Support & Validation
- Validates that `schema` is a JSON object with `"type": "object"` (or `"properties"` object) and that `"properties"` is a JSON object (returns `PdfError::InvalidInput` on invalid schemas).
- Supported property types:
  - `"string"`: matches `Key: Value`, `Key = Value`, or section heading followed by body text.
  - `"number"` / `"integer"`: extracts numeric values (stripping common currency/unit prefixes/commas) and parses as `f64` / `i64`.
  - `"boolean"`: parses `true`/`false`/`yes`/`no`/`1`/`0`.
  - `"array"`: extracts bulleted/numbered list items or comma-separated values under the matching key/heading, coercing elements to `items.type` if specified.
  - `"object"`: recursively extracts nested `properties` from the relevant section or full text.
- Validates `required` fields and types on the resulting JSON; returns `PdfError::InvalidInput` when `strict_required` is `true` and a required field is missing or fails type validation.
