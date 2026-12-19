# Spec 199: Steganographic PDF Fingerprinting (`pdf_fingerprint`)

## Overview
Pure-Rust steganographic PDF fingerprinting for leak-tracing and recipient attribution without altering visible rendering, with zero new external crate dependencies.

## Design
1. **Payload**:
   - `recipient_id: String`
   - `issued_at: Option<String>` (optional ISO-8601 timestamp)
   - `metadata: Option<String>` (optional custom metadata)
   - `tag: Option<String>` (hex-encoded HMAC-SHA256 tag over `recipient_id` + `issued_at` + `metadata` when `secret` is provided)
2. **Embedding (`pdf_fingerprint_embed_bytes`, `pdf_fingerprint_embed_path`)**:
   - Encodes the payload as JSON, base64-encodes it, and embeds it into the PDF structure using `lopdf`:
     - Stores a hidden `Stream` object in the PDF with `/Type /PaperPilotFingerprint` and `/Subtype /ApplicationData`, referenced from the PDF `/Catalog` under `/PPFingerprint`.
     - Does not modify page content streams or visual rendering.
3. **Extraction & Verification (`pdf_fingerprint_extract_bytes`, `pdf_fingerprint_extract_path`)**:
   - Reads `/PPFingerprint` from the PDF `/Catalog`, decodes the base64 JSON payload.
   - Returns `Ok(None)` if the PDF is not fingerprinted.
   - If `secret` is provided, recomputes the HMAC-SHA256 tag and sets `valid = constant_time_eq(computed, payload.tag)`.
   - If `secret` is `None`, sets `valid = payload.tag.is_none()` (or `true` if no tag was present).

## Public API
- `PdfFingerprintOptions { pub recipient_id: String, pub secret: Option<String>, pub issued_at: Option<String>, pub metadata: Option<String> }`
- `PdfFingerprintPayload { pub recipient_id: String, pub issued_at: Option<String>, pub metadata: Option<String>, pub tag: Option<String>, pub valid: bool }`
- `pdf_fingerprint_embed_bytes(pdf_bytes: &[u8], options: &PdfFingerprintOptions) -> Result<Vec<u8>>`
- `pdf_fingerprint_extract_bytes(pdf_bytes: &[u8], secret: Option<&str>) -> Result<Option<PdfFingerprintPayload>>`
- `pdf_fingerprint_embed_path(input_path: &Path, output_path: &Path, options: &PdfFingerprintOptions) -> Result<()>`
- `pdf_fingerprint_extract_path(input_path: &Path, secret: Option<&str>) -> Result<Option<PdfFingerprintPayload>>`
