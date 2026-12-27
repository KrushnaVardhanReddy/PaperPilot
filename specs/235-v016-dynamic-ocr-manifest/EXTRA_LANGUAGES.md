# Adding Extra OCR Languages Beyond `monkt/paddleocr-onnx`

PaperPilot's default OCR model repository (`monkt/paddleocr-onnx`) hosts 10 script packs (`hi`, `ar`, `ko`, `ja`, `cyrillic`, `latin`, `te`, `ta`, `th`, `el`). When a user requests an additional language supported by PaddleOCR (for example, Bengali `bn`), follow this reproducible process to export, host, and register it.

## Prerequisites

Install the Python export and upload dependencies in a clean virtual environment:

```bash
pip install paddlepaddle paddle2onnx huggingface_hub
```

Log in to Hugging Face if uploading to a new or existing repo:

```bash
huggingface-cli login
```

## Step 1: Export `rec.onnx` and `dict.txt`

Run `scripts/export_paddleocr_onnx.py` with the PaddleOCR inference model tarball URL and dictionary URL.

Example for Bengali (`bn`, `bn_PP-OCRv3_rec_infer`):

```bash
python3 scripts/export_paddleocr_onnx.py \
  --lang bn \
  --name "Bengali" \
  --script "Bengali" \
  --repo-dir bengali \
  --model-url https://paddleocr.bj.bcebos.com/PP-OCRv3/multilingual/bn_PP-OCRv3_rec_infer.tar \
  --dict-url https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/release/2.7/ppocr/utils/dict/bn_dict.txt \
  --hf-repo <your-hf-org>/paddleocr-extra-onnx
```

This downloads the PaddleOCR model, exports `rec.onnx` via `paddle2onnx`, downloads `dict.txt`, and stages both in `build/ocr-export/bengali/`.

## Step 2: Upload to Hugging Face

Run the `huggingface-cli upload` command printed by the script:

```bash
huggingface-cli upload <your-hf-org>/paddleocr-extra-onnx build/ocr-export/bengali languages/bengali --repo-type model
```

## Step 3: Register the Pack in `script_models.rs`

Paste the `ScriptModelPack` snippet printed by the script into `SCRIPT_MODEL_PACKS` in `paperpilot-pdf/src/operations/script_models.rs`:

```rust
    ScriptModelPack {
        code: "bn",
        name: "Bengali",
        script: "Bengali",
        rec_filename: "rec_bn.onnx",
        dict_filename: "dict_bn.txt",
        repo_dir: "bengali",
        size_mb: 12,
        base_url_override: Some("https://huggingface.co/<your-hf-org>/paddleocr-extra-onnx/resolve/main/languages"),
    },
```

- `base_url_override: Some(...)` ensures `rec_url()` and `dict_url()` resolve to the custom repo by default.
- If `PAPERPILOT_OCR_MODEL_BASE_URL` is explicitly set in the environment, it still takes precedence over `base_url_override` (useful for air-gapped mirrors).

## Step 4: Verify

Run the `script_models` unit tests and E2E OCR tests:

```bash
cargo test -p paperpilot-pdf --lib -j 4 script_models
cargo test -p paperpilot-pdf --test multi_script_ocr_e2e -j 4
```
