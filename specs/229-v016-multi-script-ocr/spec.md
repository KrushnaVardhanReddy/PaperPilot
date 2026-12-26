# Spec 229: Mixed-Language / Multi-Script OCR (`OcrsBackend`)

## Context
`OcrsBackend` in `paperpilot-pdf/src/operations/ocr.rs` currently initializes a single `rusto::RustO` engine from fixed model filenames (`det.rten`/`det.onnx`, `rec.rten`/`rec.onnx`, `ppocr_keys_v1.txt`/`dict.txt`) and ignores `OcrOptions::language` (`_options: &OcrOptions`).

Documents that mix English headings with regional scripts (e.g., CJK, Devanagari, Arabic, Cyrillic) or specify a target language/script via `OcrOptions::language` need script-aware model selection and multi-script recognition support (Phase 6.8, Discussion #411).

## Goals
1. **Language / Script Parsing**: Parse `OcrOptions::language` (supporting single codes like `"en"`, `"zh"`, `"ja"`, `"ko"`, `"hi"` and multi-script lists like `"en+zh"` or `"en,ja"`) into normalized script/language identifiers.
2. **Per-Script Model Resolution**: Extend model lookup (`find_model_for_language` / `find_model`) to resolve script-specific recognition models and dictionaries (e.g. `rec_<lang>.rten` / `rec_<lang>.onnx` and `dict_<lang>.txt` / `ppocr_keys_<lang>.txt`), falling back cleanly to the default `rec` / `dict` when no script-specific model is present or when `language` is `None`.
3. **Multi-Script Recognition & Engine Caching**:
   - Cache initialized `rusto::RustO` engines per script key inside `OcrsBackend` so repeated pages/images do not re-load models.
   - When multiple scripts are requested (e.g. `"en+zh"`), run recognition with the configured script engines and merge/deduplicate overlapping `OcrWord`s cleanly.
4. **Clear Diagnostics**: Return actionable error messages when a requested script model is explicitly required but missing, or fall back gracefully when using default/auto mode.

## Non-Goals
- Downloading models automatically at runtime during `recognize_image` (model download remains in `paperpilot ocr setup` / settings).
- Changing the `OcrBackend` trait signature.
