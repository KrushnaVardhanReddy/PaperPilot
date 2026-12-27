# Spec 235: Dynamic OCR Script Manifest & Configurable Base URL

## Goal
Eliminate hardcoded per-pack Hugging Face URLs in `SCRIPT_MODEL_PACKS`, support a configurable model base URL via `PAPERPILOT_OCR_MODEL_BASE_URL`, and cache discovered script directories from the Hugging Face tree API in `<models_dir>/script_manifest.json` with a 7-day TTL.

## Requirements
1. **Dynamic URL Construction (`paperpilot-pdf/src/operations/script_models.rs`)**:
   - Replace `rec_url` and `dict_url` fields in `ScriptModelPack` with `repo_dir: &'static str` (e.g., `"hindi"`, `"arabic"`, `"korean"`, `"chinese"`, `"eslav"`, `"latin"`, `"telugu"`, `"tamil"`, `"thai"`, `"greek"`).
   - Add `DEFAULT_OCR_MODEL_BASE_URL = "https://huggingface.co/monkt/paddleocr-onnx/resolve/main/languages"`.
   - Add `resolve_model_base_url() -> String` reading `PAPERPILOT_OCR_MODEL_BASE_URL` (trimmed, trailing `/` stripped; falling back to `DEFAULT_OCR_MODEL_BASE_URL` when unset or empty).
   - Add `ScriptModelPack::rec_url(&self) -> String` and `ScriptModelPack::dict_url(&self) -> String` (and `rec_url_with_base(&self, base_url: &str)` / `dict_url_with_base(&self, base_url: &str)`) constructing `<base>/<repo_dir>/rec.onnx` and `<base>/<repo_dir>/dict.txt`.
   - Update `paperpilot-pdf/src/operations/ocr.rs` and `paperpilot-cli/src/commands/ocr_setup.rs` to call `pack.rec_url()` and `pack.dict_url()`.

2. **Local Manifest Cache (`<models_dir>/script_manifest.json`, 7-day TTL)**:
   - Store discovered script directory names from `https://huggingface.co/api/models/monkt/paddleocr-onnx/tree/main/languages` in `<models_dir>/script_manifest.json` with `fetched_at_epoch_secs: u64` and `directories: Vec<String>`.
   - `MANIFEST_TTL_SECS = 7 * 24 * 60 * 60` (7 days).
   - Refresh only when:
     - `--refresh` is passed to `ocr-setup`, OR
     - an unknown language code is requested and the cache is missing or expired (> 7 days).
   - Respect `PAPERPILOT_OFFLINE=1` (or `"true"`, case-insensitive): skip network fetch and return an actionable error or use cached manifest if available.
   - Support `--refresh` and `--clear-cache` flags on `paperpilot ocr-setup`.

3. **Tests**:
   - Unit tests in `script_models.rs`:
     - `resolve_model_base_url()` default and `PAPERPILOT_OCR_MODEL_BASE_URL` override (including trailing slash stripping).
     - `ScriptModelPack::rec_url()` and `dict_url()` dynamic construction.
     - `ScriptManifest` serialization/deserialization, 7-day TTL expiration check, and `clear_manifest_cache`.
   - Update `paperpilot-pdf/tests/multi_script_ocr_e2e.rs` to use `pack.rec_url()` / `pack.dict_url()`.
   - Update `paperpilot-cli/src/cli.rs` tests for `--refresh` and `--clear-cache`.
