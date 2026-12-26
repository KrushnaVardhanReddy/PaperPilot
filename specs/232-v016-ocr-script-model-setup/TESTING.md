# Testing Guide: Script-Specific OCR Model Setup (`ocr-setup`)

## 1. List Available Script Model Packs
```bash
cargo run -p paperpilot-cli -- ocr-setup --list
```
Expected output:
- Prints the resolved OCR models directory (e.g. `$XDG_DATA_HOME/paperpilot/ocr_models` or `$PAPERPILOT_OCR_MODELS_DIR`).
- Lists `hi`, `ar`, `ko`, `ja`, `cyrillic`, and `latin` with their approximate sizes, installation status (`[installed]` / `[not installed]`), and expected filenames (`rec_<lang>.onnx`, `dict_<lang>.txt`).

## 2. Download & Install a Script Pack (e.g. Hindi)
```bash
cargo run -p paperpilot-cli -- ocr-setup --language hi
```
You can also install multiple packs at once using `,` or `+`:
```bash
cargo run -p paperpilot-cli -- ocr-setup --language "hi,ar"
```
Expected output:
- Downloads `rec_hi.onnx` and `dict_hi.txt` into the OCR models directory.
- Re-running the same command prints `[skip] hi (Hindi (Devanagari)) already installed`.

## 3. Air-Gapped / `PAPERPILOT_OCR_MODELS_DIR` Manual Drop-In
For offline or air-gapped environments:
1. Copy `det.onnx`, `rec_<lang>.onnx`, and `dict_<lang>.txt` into a local directory (e.g. `/opt/paperpilot/ocr-models`).
2. Export `PAPERPILOT_OCR_MODELS_DIR`:
   ```bash
   export PAPERPILOT_OCR_MODELS_DIR=/opt/paperpilot/ocr-models
   ```
3. Verify detection:
   ```bash
   cargo run -p paperpilot-cli -- ocr-setup --list
   ```
   The manually placed packs will show `[installed]`.

## 4. Running OCR with `--language auto` and `--language "en+hi"`
- **PDF OCR**:
  ```bash
  cargo run -p paperpilot-cli -- ocr --input scanned_hindi.pdf --output out.pdf --language "en+hi"
  ```
- **Image OCR**:
  ```bash
  cargo run -p paperpilot-cli -- ocr-image --input page.png --output out.txt --language auto
  cargo run -p paperpilot-cli -- ocr-image --input page.png --output out.txt --language "en+hi"
  ```

## 5. Desktop UI Testing
1. Launch the Desktop app (`pnpm --filter desktop tauri dev` or `pnpm --filter desktop dev`).
2. Open **Settings** -> **OCR Models**.
3. Verify the **Script-Specific Language Packs** section (`data-testid="ocr-script-packs"`) lists `hi`, `ar`, `ko`, `ja`, `cyrillic`, and `latin` with their `rec_<lang>.onnx` + `dict_<lang>.txt` filenames and CLI setup command.
