# Spec 232: Script-Specific OCR Model Setup (`paperpilot ocr setup`)

## Goal
Provide a shared script-specific OCR model registry, CLI subcommand (`paperpilot ocr-setup` / `paperpilot ocr setup`), Desktop UI Settings support, and a comprehensive `TESTING.md` guide so users can list, download, and configure script-specific PaddleOCR v4 ONNX recognition models (`rec_<lang>.onnx` + `dict_<lang>.txt`) for non-Latin scripts (`hi`, `ar`, `ko`, `ja`, `cyrillic`, `latin`, etc.).

## Requirements
1. **Shared Script Model Registry (`paperpilot-pdf`)**:
   - Define `ScriptModelPack` struct with `code`, `name`, `script`, `rec_filename`, `dict_filename`, `rec_url`, `dict_url`, `size_mb`.
   - Include supported script packs: `hi` (Hindi / Devanagari), `ar` (Arabic), `ko` (Korean), `ja` (Japanese), `cyrillic` (Cyrillic), `latin` (Latin / English).
   - Provide lookup by code (case-insensitive), `--list` formatting helper, and `--language` comma/plus-separated parsing & validation.
2. **CLI (`paperpilot-cli`)**:
   - Add `OcrSetup` subcommand (`ocr-setup`, alias `ocr setup` / `ocr_setup`) with:
     - `--list`: print available script model packs and their installation status in the models directory.
     - `--language <CODES>`: comma- or `+`-separated language/script codes (e.g., `hi`, `hi,ar`, `en+hi`) to download into `PAPERPILOT_OCR_MODELS_DIR` (or default user data dir).
     - `--models-dir <PATH>`: optional override for the target models directory.
   - Add CLI parsing & unit tests.
3. **Desktop UI (`apps/desktop`)**:
   - Extend `OcrModelDownloader.svelte` (or Settings OCR section) to display available script model packs, their installation status, and allow downloading/installing script packs.
   - Add unit tests for script model pack helpers/UI if applicable.
4. **Testing Guide (`specs/232-v016-ocr-script-model-setup/TESTING.md`)**:
   - Step-by-step instructions for `paperpilot ocr-setup --list`, `paperpilot ocr-setup --language hi`, air-gapped `PAPERPILOT_OCR_MODELS_DIR` manual drop-in, running `paperpilot ocr` / `ocr-image --language auto` and `--language "en+hi"`, and Desktop UI testing.
