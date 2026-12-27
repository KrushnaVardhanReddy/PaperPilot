#!/usr/bin/env python3
"""Run public document-AI benchmark fixtures against a PaperPilot CLI binary."""

import argparse
import json
import os
import re
import subprocess
import tempfile
import time


def word_recall(pred_text: str, gt_words: list[str]) -> tuple[float, int, int]:
    pred_set = set(re.findall(r"\w+", pred_text.lower()))
    gt_set = set(w.lower() for w in gt_words if re.search(r"\w", w))
    if not gt_set:
        return 0.0, 0, 0
    hit = len(pred_set & gt_set)
    return (hit / len(gt_set)) * 100.0, hit, len(gt_set)


def run_cli(bin_path: str, args: list[str]) -> tuple[int, str, str, float]:
    t0 = time.perf_counter()
    proc = subprocess.run([bin_path] + args, capture_output=True, text=True)
    dt_ms = (time.perf_counter() - t0) * 1000.0
    return proc.returncode, proc.stdout, proc.stderr, dt_ms


def main() -> int:
    parser = argparse.ArgumentParser(description="Run public doc-AI benchmarks.")
    parser.add_argument(
        "--bin",
        default="./target/release/paperpilot",
        help="Path to paperpilot or paperpilot-enterprise binary",
    )
    args = parser.parse_args()

    script_dir = os.path.dirname(os.path.abspath(__file__))
    fix_dir = os.path.join(script_dir, "fixtures", "public_doc_ai")
    manifest_path = os.path.join(fix_dir, "manifest.json")

    with open(manifest_path, "r", encoding="utf-8") as f:
        manifest = json.load(f)

    rows = []
    all_ok = True

    with tempfile.TemporaryDirectory(prefix="paperpilot_docai_") as tmpdir:
        for idx, entry in enumerate(manifest):
            in_path = os.path.join(fix_dir, entry["file"])
            op = entry["operation"]
            ext = ".json" if op == "extract-tables" else ".txt"
            out_path = os.path.join(tmpdir, f"out_{idx}{ext}")

            rc, _out, err, dt_ms = run_cli(
                args.bin, [op, "--input", in_path, "--output", out_path]
            )
            if rc != 0:
                all_ok = False
                err_msg = err.strip().splitlines()[-1] if err.strip() else f"rc={rc}"
                rows.append(
                    (f"{entry['file']} ({entry['source']})", op, f"{dt_ms:.0f} ms", f"FAILED ({err_msg})")
                )
                continue

            if op == "ocr-image":
                pred = open(out_path, "r", encoding="utf-8").read()
                pct, hit, tot = word_recall(pred, entry["gt_words"])
                quality = f"word recall: {pct:.1f}% ({hit}/{tot}), {len(pred)} chars"
            elif op == "pdf-to-markdown":
                pred = open(out_path, "r", encoding="utf-8").read()
                sections = entry["gt_sections"]
                found = sum(1 for s in sections if s.lower() in pred.lower())
                quality = f"{found}/{len(sections)} key sections, {len(pred)} chars"
            elif op == "extract-tables":
                tdata = json.load(open(out_path, "r", encoding="utf-8"))
                n_tables = tdata.get("total_tables", len(tdata) if isinstance(tdata, list) else 0)
                quality = f"{n_tables} tables extracted"
                if n_tables < entry.get("min_tables", 0):
                    all_ok = False
            else:
                quality = "ok"

            rows.append((f"{entry['file']} ({entry['source']})", op, f"{dt_ms:.0f} ms", quality))

    print("| Sample | Operation | Latency | Accuracy / Quality |")
    print("|---|---|---|---|")
    for sample, op, lat, qual in rows:
        print(f"| {sample} | `{op}` | {lat} | {qual} |")

    return 0 if all_ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
