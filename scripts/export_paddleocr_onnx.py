#!/usr/bin/env python3
"""
Export a PaddleOCR recognition model to ONNX (`rec.onnx`) + `dict.txt`
for hosting on Hugging Face and registering in PaperPilot's `SCRIPT_MODEL_PACKS`.

Example (Bengali):
    python3 scripts/export_paddleocr_onnx.py \
        --lang bn \
        --name "Bengali" \
        --script "Bengali" \
        --repo-dir bengali \
        --model-url https://paddleocr.bj.bcebos.com/PP-OCRv3/multilingual/bn_PP-OCRv3_rec_infer.tar \
        --dict-url https://raw.githubusercontent.com/PaddlePaddle/PaddleOCR/release/2.7/ppocr/utils/dict/bn_dict.txt \
        --hf-repo <your-org>/paddleocr-extra-onnx
"""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path


def download_file(url: str, dest: Path) -> None:
    print(f"Downloading {url} -> {dest}")
    dest.parent.mkdir(parents=True, exist_ok=True)
    urllib.request.urlretrieve(url, dest)


def extract_tar(tar_path: Path, extract_dir: Path) -> Path:
    print(f"Extracting {tar_path} -> {extract_dir}")
    extract_dir.mkdir(parents=True, exist_ok=True)
    with tarfile.open(tar_path, "r:*") as tf:
        tf.extractall(extract_dir)
    # Locate directory containing inference.pdmodel
    for root, _, files in os.walk(extract_dir):
        if "inference.pdmodel" in files:
            return Path(root)
    raise FileNotFoundError(
        f"Could not find inference.pdmodel inside {tar_path}"
    )


def export_to_onnx(model_dir: Path, onnx_path: Path, opset: int = 11) -> None:
    cmd = [
        "paddle2onnx",
        "--model_dir",
        str(model_dir),
        "--model_filename",
        "inference.pdmodel",
        "--params_filename",
        "inference.pdiparams",
        "--save_file",
        str(onnx_path),
        "--opset_version",
        str(opset),
        "--enable_onnx_checker",
        "True",
    ]
    print("Running:", " ".join(cmd))
    subprocess.run(cmd, check=True)


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Export a PaddleOCR recognition model to ONNX for PaperPilot."
    )
    parser.add_argument("--lang", required=True, help="Short language code (e.g. bn)")
    parser.add_argument("--name", required=True, help="Human-readable name (e.g. Bengali)")
    parser.add_argument("--script", required=True, help="Script family name (e.g. Bengali)")
    parser.add_argument("--repo-dir", required=True, help="Remote directory name (e.g. bengali)")
    parser.add_argument("--model-url", required=True, help="URL to PaddleOCR *_rec_infer.tar")
    parser.add_argument("--dict-url", required=True, help="URL to PaddleOCR *_dict.txt")
    parser.add_argument(
        "--hf-repo",
        default="<your-hf-org>/paddleocr-extra-onnx",
        help="Target Hugging Face model repo ID",
    )
    parser.add_argument(
        "--output-dir",
        default="build/ocr-export",
        help="Local staging directory (default: build/ocr-export)",
    )
    parser.add_argument("--opset", type=int, default=11, help="ONNX opset version (default: 11)")
    args = parser.parse_args()

    out_dir = Path(args.output_dir) / args.repo_dir
    work_dir = Path(args.output_dir) / f"_work_{args.repo_dir}"
    out_dir.mkdir(parents=True, exist_ok=True)
    work_dir.mkdir(parents=True, exist_ok=True)

    tar_path = work_dir / "model.tar"
    download_file(args.model_url, tar_path)
    model_dir = extract_tar(tar_path, work_dir / "extracted")

    onnx_path = out_dir / "rec.onnx"
    export_to_onnx(model_dir, onnx_path, opset=args.opset)

    dict_path = out_dir / "dict.txt"
    download_file(args.dict_url, dict_path)

    size_mb = max(1, round((onnx_path.stat().st_size + dict_path.stat().st_size) / (1024 * 1024)))
    base_url = f"https://huggingface.co/{args.hf_repo}/resolve/main/languages"

    print("\n=== Export Complete ===")
    print(f"Staged files in: {out_dir}")
    print(f"  - {onnx_path} ({onnx_path.stat().st_size} bytes)")
    print(f"  - {dict_path} ({dict_path.stat().st_size} bytes)")

    print("\n=== 1. Upload to Hugging Face ===")
    print(
        f"huggingface-cli upload {args.hf_repo} {out_dir} languages/{args.repo_dir} --repo-type model"
    )

    print("\n=== 2. Add to paperpilot-pdf/src/operations/script_models.rs (SCRIPT_MODEL_PACKS) ===")
    print(
        f"""    ScriptModelPack {{
        code: "{args.lang}",
        name: "{args.name}",
        script: "{args.script}",
        rec_filename: "rec_{args.lang}.onnx",
        dict_filename: "dict_{args.lang}.txt",
        repo_dir: "{args.repo_dir}",
        size_mb: {size_mb},
        base_url_override: Some("{base_url}"),
    }},"""
    )

    # Clean up temporary tar/extracted files
    shutil.rmtree(work_dir, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
