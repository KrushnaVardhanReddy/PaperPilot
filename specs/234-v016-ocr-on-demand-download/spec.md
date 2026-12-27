# Spec 234: On-Demand Script Model Auto-Download for `OcrsBackend`

## Goal
When `OcrOptions::language` explicitly requests a supported script code (e.g., `hi`, `ar`, `ko`, `ja`, `cyrillic`, `latin` from `SCRIPT_MODEL_PACKS`) and its `rec_<lang>.onnx` / `dict_<lang>.txt` are not yet present in the OCR models directory, `OcrsBackend` should automatically download them on demand (unless `PAPERPILOT_OFFLINE=1` / air-gapped mode is set).

## Requirements
1. **On-Demand Download Trigger**:
   - In `OcrsBackend::run_with_script(script_key: Some(lang), ...)` (under `#[cfg(not(target_arch = "wasm32"))]`), if `lang` is a supported script code in `SCRIPT_MODEL_PACKS` (`find_script_pack(lang)`), check if its script-specific `rec_<lang>.onnx` (or `.rten`) and `dict_<lang>.txt` (or `ppocr_keys_<lang>.txt`) are already present via `find_model`.
   - If already present locally, return `Ok` immediately without any network calls.
   - If missing, call the on-demand download helper `ensure_script_model_downloaded(lang)` before initializing `rusto::RustO`.

2. **Offline / Air-Gapped Mode**:
   - If `PAPERPILOT_OFFLINE` is set to `"1"` or `"true"` (case-insensitive), skip any network download and return a clear, actionable `PdfError::Other` mentioning `paperpilot ocr-setup --language <lang>` and `PAPERPILOT_OCR_MODELS_DIR`.

3. **Atomic Writes & Target Directory**:
   - Resolve the target models directory: `PAPERPILOT_OCR_MODELS_DIR` if set and non-empty, otherwise `$HOME/.local/share/paperpilot/models/ocr` (or `std::env::temp_dir()/paperpilot/models/ocr` fallback).
   - Create the target directory if it does not exist (`std::fs::create_dir_all`).
   - Download `rec_url` and `dict_url` from `ScriptModelPack` using `reqwest::blocking::Client` (with a reasonable timeout).
   - Write each file atomically using a `.tmp` sibling file (`<filename>.tmp`) followed by `std::fs::rename` into the final path. Clean up `.tmp` on failure.
   - If any download or I/O step fails, return a clear, actionable `PdfError::Other` mentioning `paperpilot ocr-setup --language <lang>` and `PAPERPILOT_OCR_MODELS_DIR`.

4. **Tests**:
   - Unit tests in `paperpilot-pdf/src/operations/ocr.rs`:
     - Respecting `PAPERPILOT_OFFLINE=1` (skips network download and returns actionable error when script model is missing).
     - Returning `Ok` immediately without network when script model is already present locally.
