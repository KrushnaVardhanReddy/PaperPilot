# Spec 231: Automatic OCR Language/Script Detection & Discoverable Desktop UI Selector

## Overview
Enable automatic OCR language/script detection (`"auto"` / `None` / `""`) in `paperpilot-pdf` so that all installed script-specific recognition models are discovered and used automatically without requiring manual language flags. Update the Desktop UI (`OperationsPanel.svelte`) to default to `"auto"` and provide a discoverable multi-select / preset selector for languages/scripts.

## Requirements

### 1. Backend (`paperpilot-pdf/src/operations/ocr.rs`)
- **Auto-discovery**: When `OcrOptions::language` is `None`, `""`, or `"auto"` (case-insensitive, trimmed):
  - Automatically discover all installed script-specific recognition models (`rec_<lang>.rten` or `rec_<lang>.onnx` with matching `dict_<lang>.txt` or `ppocr_keys_<lang>.txt`) in the models directory.
  - Also include the default `rec` (`rec.rten` / `rec.onnx` with `ppocr_keys_v1.txt` / `dict.txt`) model as part of the discovered candidates (or fallback if no script-specific models exist).
  - Return a deterministic, deduplicated list of script codes (e.g., sorted or default + sorted script codes) so multi-script recognition runs across all installed scripts.
- **`parse_language_list`**:
  - Treat `"auto"` (case-insensitive) as empty/auto-detect (or handle `"auto"` cleanly in `parse_language_list` / `discover_installed_scripts`).

### 2. Desktop UI (`apps/desktop`)
- **`OperationsPanel.svelte`**:
  - Default `ocrLanguage` to `"auto"` instead of `"en"`.
  - Provide a discoverable selector (e.g. preset/multi-select chips or checkboxes for `Auto (detect installed scripts)`, `English (en)`, `Chinese (zh)`, `Japanese (ja)`, `Korean (ko)`, `Hindi (hi)`) alongside or bound to the `ocrLanguage` input, building `"auto"` or `"en+zh"` etc.
- **`operationArgsBuilder.ts` / `operationArgsBuilder.test.ts`**:
  - Ensure `"auto"` is passed through cleanly (or handled consistently) and covered by unit tests.

## Verification
- `cargo test -p paperpilot-pdf --lib -j 4` passes.
- Desktop UI tests (`operationArgsBuilder.test.ts`) pass.
- Local AI review on `git diff` + `specs/231-v016-ocr-auto-language-ui/`.
