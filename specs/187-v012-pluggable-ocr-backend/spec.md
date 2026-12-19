# Spec 187: Pluggable `OcrBackend` Trait (`v0.12.0`)

## Summary

Extract a pluggable `OcrBackend` trait from `paperpilot-pdf/src/operations/ocr.rs` so that `OcrsBackend` (pure-Rust/WASM-safe `ocrs` + `rten` via `rusto`) is the default backend, while `PaperPilot-Enterprise` (`oar-ocr`, `oar-ocr-vl`) and custom callers can inject their own `OcrBackend` implementation without duplicating PDF image extraction, stitching, preprocessing, or PDF text-layer coordinate mapping.

## Motivation

Currently, `OcrOperationImpl::execute` in `paperpilot-pdf/src/operations/ocr.rs` hardcodes `rusto::RustO` initialization and `detect_text` calls inline with PDF page traversal, image XObject stitching, `preprocess_for_ocr`, and transparent PDF text-layer injection. Extracting `OcrBackend` decouples inference from PDF manipulation.

## Design

### Types

- `OcrOptions`:
  - `pub language: Option<String>`
- `OcrBoundingBox`:
  - `pub left: f32`
  - `pub top: f32`
  - `pub width: f32`
  - `pub height: f32`
- `OcrWord`:
  - `pub text: String`
  - `pub frame: OcrBoundingBox`
- `OcrResult`:
  - `pub words: Vec<OcrWord>`

### Trait

```rust
pub trait OcrBackend: Send + Sync {
    fn name(&self) -> &str;
    fn recognize_image(&self, image_bytes: &[u8], options: &OcrOptions) -> OperationResult<OcrResult>;
}
```

### Implementations

- `OcrsBackend`:
  - Default pure-Rust/WASM-safe implementation wrapping `rusto::RustO` (`ocrs` + `rten`).
  - `OcrsBackend::new() -> OperationResult<Self>` discovers models via `find_model` and initializes `rusto::RustO`.
  - `name(&self) -> &str` returns `"ocrs"`.
  - `recognize_image(&self, image_bytes: &[u8], options: &OcrOptions) -> OperationResult<OcrResult>` runs `detect_text` and maps `Structured` results to `OcrResult`.

### Integration in `OcrOperationImpl`

- Add `pub backend: Option<Arc<dyn OcrBackend>>` to `OcrOperationImpl` (default `None`).
- Add `pub fn with_backend(mut self, backend: Arc<dyn OcrBackend>) -> Self`.
- In `OcrOperationImpl::execute`:
  - If `self.backend` is `Some(b)`, use `b`.
  - If `self.backend` is `None`, initialize `Arc::new(OcrsBackend::new()?)`.
  - All PDF XObject extraction, canvas stitching, `preprocess_for_ocr`, JPEG encoding, coordinate mapping, transparent `ExtGState` text-layer injection, and line sorting remain shared.

### Re-exports

- `paperpilot_pdf::operations::ocr::{OcrBackend, OcrBoundingBox, OcrOptions, OcrResult, OcrWord, OcrsBackend, OcrOperation, OcrOperationImpl}`
- `paperpilot_pdf::{OcrBackend, OcrBoundingBox, OcrOptions, OcrResult, OcrWord, OcrsBackend}` (gated by `#[cfg(feature = "ocr")]`).

## Verification

- Unit test with a custom mock `OcrBackend` injected into `OcrOperationImpl::with_backend(...)` verifying:
  - `backend.name()` and `backend.recognize_image(...)` are invoked.
  - Recognized words are mapped into the PDF text layer and `extracted_text`.
  - Works without local `det.rten`/`rec.rten` model files on disk.
- Existing `ocr.rs` tests continue to pass.
- `CARGO_BUILD_JOBS=4 cargo test -p paperpilot-pdf --lib` passes with zero warnings/errors.
