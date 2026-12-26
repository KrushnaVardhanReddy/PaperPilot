# Spec 230: Wire `language` for OCR Through All Interfaces

## Summary
Wire the `language` parameter (e.g., `"en"`, `"en+zh"`, `"eng"`) for OCR operations through all user-facing interfaces:
1. **CLI (`paperpilot-cli`)**:
   - `extract ocr` (`ExtractionCommands::Ocr`): add `--language <LANGUAGE>` optional flag, pass it to `group_c::handle_ocr`, and set `op.language = language.map(str::to_string)`. Update existing callers (`commands/ask.rs`) to pass `None`.
   - `ocr-image` (`Commands::OcrImage`): add `--language <LANGUAGE>` optional flag, pass it to `ocr_image::handle_ocr_image_command`, and set `OcrImageOptions { language }`.
2. **Python SDK (`paperpilot-py`)**:
   - `ocr_image(image, language=None)` already accepts `language: Option<String>` and passes it to `OcrImageOptions { language }`.
   - Add `ocr(pdf_bytes, language=None)` (or `pdf_ocr`)? Wait: `paperpilot-py` currently exposes `ocr_image` (which already has `language: Option<String>`). We should verify `ocr_image` with `language` in `paperpilot-py` tests, and optionally expose `ocr_pdf(pdf_bytes, language=None)` if needed, or document that `ocr_image` already has `language` wired.
3. **Desktop UI (`apps/desktop`)**:
   - `OperationsPanel.svelte`: add `ocrLanguage` state (default `"en"`), add a language selector/input in the OCR tool panel, and pass `ocrLanguage` to `buildOperationArgs`.
   - `operationArgsBuilder.ts`: destructure `ocrLanguage` and include `...(ocrLanguage ? { language: ocrLanguage } : {})` in `ocr`, `pdf_ocr`, and `ocr-image` args.

## Acceptance Criteria
- `paperpilot-cli`: `extract ocr --language en+zh` and `ocr-image --language en+zh` parse `--language` and forward it to `OcrOperationImpl.language` / `OcrImageOptions.language`.
- `paperpilot-py`: `ocr_image` accepts `language` (verified by unit/Rust test).
- `apps/desktop`: `buildOperationArgs` for `ocr`, `pdf_ocr`, and `ocr-image` includes `language` when `ocrLanguage` is non-empty, and `OperationsPanel.svelte` exposes an OCR language control.
- All unit tests pass (`cargo test -p paperpilot-cli --lib -j 4`, `npm test` in `apps/desktop`).
