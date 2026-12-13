#!/usr/bin/env python3
"""Reproducible benchmark suite for the `paperpilot` Python module."""

from __future__ import annotations

import json
import os
import platform
import statistics
import sys
import tempfile
import time
from pathlib import Path
from typing import Any, Callable

import paperpilot

REPO_ROOT = Path(__file__).resolve().parents[2]

FIXTURES = [
    ("sample_tiny.pdf", REPO_ROOT / "paperpilot-pdf/tests/fixtures/sample.pdf"),
    ("slides_8_pages.pdf", REPO_ROOT / "ManaulTestingFixtures/pdf_nup/Input/slides_8_pages.pdf"),
    ("sample_web.pdf", REPO_ROOT / "apps/web/public/samples/sample.pdf"),
    ("pr_211_ast.pdf", REPO_ROOT / "eval_docx/PR_211_pdf_oxide_ast.pdf"),
    ("get_started_smallpdf.pdf", REPO_ROOT / "fixtures/Get_Started_With_Smallpdf.pdf"),
]

WARMUP_ITERS = 2
BENCH_ITERS = 10


def bench_fn(fn: Callable[[], Any], warmup: int = WARMUP_ITERS, iters: int = BENCH_ITERS) -> dict[str, Any]:
    for _ in range(warmup):
        fn()
    times_ms: list[float] = []
    for _ in range(iters):
        t0 = time.perf_counter()
        fn()
        t1 = time.perf_counter()
        times_ms.append((t1 - t0) * 1000.0)
    return {
        "median_ms": statistics.median(times_ms),
        "mean_ms": statistics.mean(times_ms),
        "min_ms": min(times_ms),
        "max_ms": max(times_ms),
    }


def main() -> None:
    env_info = {
        "python": sys.version.split()[0],
        "platform": platform.platform(),
        "machine": platform.machine(),
        "cpu_count": os.cpu_count(),
        "paperpilot_version": getattr(paperpilot, "__version__", "unknown"),
    }

    pdfs: list[dict[str, Any]] = []
    for label, path in FIXTURES:
        data = path.read_bytes()
        info = paperpilot.info_bytes(data)
        pdfs.append({
            "label": label,
            "path": str(path),
            "rel_path": str(path.relative_to(REPO_ROOT)),
            "bytes": data,
            "size_bytes": len(data),
            "pages": info.get("pages", info.get("page_count", 1)),
        })

    # Pre-encrypt one PDF for decrypt benchmark
    encrypted_bytes = paperpilot.encrypt_bytes(pdfs[1]["bytes"], "user123", "owner123")

    with tempfile.TemporaryDirectory() as tmpdir:
        out_dir = Path(tmpdir)

        # Define tools to benchmark: (name, callable_factory(pdf_dict) -> Callable)
        # Note: most paperpilot functions take `bytes` directly.
        tools: list[tuple[str, Callable[[dict[str, Any]], Callable[[], Any]], str]] = [
            ("info", lambda p: lambda: paperpilot.info(p["bytes"]), "bytes"),
            ("info_bytes", lambda p: lambda: paperpilot.info_bytes(p["bytes"]), "bytes"),
            ("extract_text", lambda p: lambda: paperpilot.extract_text(p["bytes"]), "bytes"),
            ("extract_text_bytes", lambda p: lambda: paperpilot.extract_text_bytes(p["bytes"]), "bytes"),
            ("to_markdown", lambda p: lambda: paperpilot.to_markdown(p["bytes"]), "bytes"),
            ("to_markdown_bytes", lambda p: lambda: paperpilot.to_markdown_bytes(p["bytes"]), "bytes"),
            ("document_to_markdown", lambda p: lambda: paperpilot.document_to_markdown(p["bytes"]), "bytes"),
            ("document_to_markdown_bytes", lambda p: lambda: paperpilot.document_to_markdown_bytes(p["bytes"]), "bytes"),
            ("chunk_rag", lambda p: lambda: paperpilot.chunk_rag(p["bytes"]), "bytes"),
            ("chunk_rag_bytes", lambda p: lambda: paperpilot.chunk_rag_bytes(p["bytes"]), "bytes"),
            ("to_tree", lambda p: lambda: paperpilot.to_tree(p["path"]), "path"),
            ("to_tree_bytes", lambda p: lambda: paperpilot.to_tree_bytes(p["bytes"]), "bytes"),
            ("to_json", lambda p: lambda: paperpilot.to_json(p["bytes"]), "bytes"),
            ("to_html", lambda p: lambda: paperpilot.to_html(p["bytes"]), "bytes"),
            ("to_epub", lambda p: lambda: paperpilot.to_epub(p["bytes"]), "bytes"),
            ("extract_tables", lambda p: lambda: paperpilot.extract_tables(p["bytes"]), "bytes"),
            ("extract_patterns", lambda p: lambda: paperpilot.extract_patterns(p["bytes"], r"\d+"), "bytes"),
            ("scan_pii", lambda p: lambda: paperpilot.scan_pii(p["bytes"]), "bytes"),
            ("redact", lambda p: lambda: paperpilot.redact(p["bytes"], ["confidential"]), "bytes"),
            ("redact_bytes", lambda p: lambda: paperpilot.redact_bytes(p["bytes"], ["confidential"]), "bytes"),
            ("sanitize", lambda p: lambda: paperpilot.sanitize(p["bytes"]), "bytes"),
            ("sanitize_bytes", lambda p: lambda: paperpilot.sanitize_bytes(p["bytes"]), "bytes"),
            ("compress", lambda p: lambda: paperpilot.compress(p["bytes"], "medium"), "bytes"),
            ("compress_bytes", lambda p: lambda: paperpilot.compress_bytes(p["bytes"], "medium"), "bytes"),
            ("split", lambda p: lambda: paperpilot.split(p["bytes"], "1"), "bytes"),
            ("split_bytes", lambda p: lambda: paperpilot.split_bytes(p["bytes"], "1"), "bytes"),
            ("merge", lambda p: lambda: paperpilot.merge([p["bytes"], p["bytes"]]), "2x bytes"),
            ("merge_bytes", lambda p: lambda: paperpilot.merge_bytes([p["bytes"], p["bytes"]]), "2x bytes"),
            ("rotate", lambda p: lambda: paperpilot.rotate(p["bytes"], 90), "bytes"),
            ("rotate_bytes", lambda p: lambda: paperpilot.rotate_bytes(p["bytes"], 90), "bytes"),
            ("hash_pdf", lambda p: lambda: paperpilot.hash_pdf(p["path"]), "path"),
            ("validate", lambda p: lambda: paperpilot.validate(p["bytes"]), "bytes"),
            ("repair", lambda p: lambda: paperpilot.repair(p["bytes"]), "bytes"),
            ("repair_bytes", lambda p: lambda: paperpilot.repair_bytes(p["bytes"]), "bytes"),
            ("linearize", lambda p: lambda: paperpilot.linearize(p["bytes"]), "bytes"),
            ("dedup_streams", lambda p: lambda: paperpilot.dedup_streams(p["bytes"]), "bytes"),
            ("flatten", lambda p: lambda: paperpilot.flatten(p["bytes"]), "bytes"),
            ("encrypt", lambda p: lambda: paperpilot.encrypt(p["bytes"], "user123", "owner123"), "bytes"),
            ("encrypt_bytes", lambda p: lambda: paperpilot.encrypt_bytes(p["bytes"], "user123", "owner123"), "bytes"),
            ("watermark", lambda p: lambda: paperpilot.watermark(p["bytes"], "CONFIDENTIAL"), "bytes"),
            ("watermark_bytes", lambda p: lambda: paperpilot.watermark_bytes(p["bytes"], "CONFIDENTIAL"), "bytes"),
            ("bates", lambda p: lambda: paperpilot.bates(p["bytes"], 1), "bytes"),
            ("page_numbers", lambda p: lambda: paperpilot.page_numbers(p["bytes"]), "bytes"),
            ("header_footer", lambda p: lambda: paperpilot.header_footer(p["bytes"], "Header", "Footer"), "bytes"),
            ("search", lambda p: lambda: paperpilot.search(p["bytes"], "the"), "bytes"),
            ("classify", lambda p: lambda: paperpilot.classify(p["bytes"]), "bytes"),
            ("bookmarks", lambda p: lambda: paperpilot.bookmarks(p["bytes"]), "bytes"),
        ]

        results: list[dict[str, Any]] = []
        for tool_name, factory, note in tools:
            per_pdf: list[dict[str, Any]] = []
            errors: list[str] = []
            for p in pdfs:
                try:
                    stats = bench_fn(factory(p))
                    per_pdf.append({
                        "label": p["label"],
                        "size_bytes": p["size_bytes"],
                        "pages": p["pages"],
                        **stats,
                    })
                except Exception as exc:
                    errors.append(f"{p['label']}: {type(exc).__name__}: {exc}")

            if per_pdf:
                all_medians = [r["median_ms"] for r in per_pdf]
                all_means = [r["mean_ms"] for r in per_pdf]
                total_bytes = sum(r["size_bytes"] for r in per_pdf)
                total_pages = sum(r["pages"] for r in per_pdf)
                total_median_s = sum(all_medians) / 1000.0
                mb_per_s = (total_bytes / (1024 * 1024)) / total_median_s if total_median_s > 0 else 0.0
                pages_per_s = total_pages / total_median_s if total_median_s > 0 else 0.0
                results.append({
                    "tool": tool_name,
                    "median_ms": statistics.median(all_medians),
                    "mean_ms": statistics.mean(all_means),
                    "mb_per_s": mb_per_s,
                    "pages_per_s": pages_per_s,
                    "note": note,
                    "errors": errors,
                    "per_pdf": per_pdf,
                })
            else:
                results.append({
                    "tool": tool_name,
                    "median_ms": None,
                    "mean_ms": None,
                    "mb_per_s": None,
                    "pages_per_s": None,
                    "note": f"ERROR: {'; '.join(errors)}",
                    "errors": errors,
                    "per_pdf": [],
                })

        # Also benchmark decrypt on the pre-encrypted PDF
        try:
            dec_stats = bench_fn(lambda: paperpilot.decrypt_bytes(encrypted_bytes, "user123"))
            results.append({
                "tool": "decrypt / decrypt_bytes",
                "median_ms": dec_stats["median_ms"],
                "mean_ms": dec_stats["mean_ms"],
                "mb_per_s": (len(encrypted_bytes) / (1024 * 1024)) / (dec_stats["median_ms"] / 1000.0),
                "pages_per_s": 8 / (dec_stats["median_ms"] / 1000.0),
                "note": "slides_8_pages.pdf (encrypted)",
                "errors": [],
                "per_pdf": [],
            })
        except Exception as exc:
            results.append({
                "tool": "decrypt / decrypt_bytes",
                "median_ms": None,
                "mean_ms": None,
                "mb_per_s": None,
                "pages_per_s": None,
                "note": f"ERROR: {exc}",
                "errors": [str(exc)],
                "per_pdf": [],
            })

    summary = {
        "env": env_info,
        "pdfs": [
            {"label": p["label"], "rel_path": p["rel_path"], "size_bytes": p["size_bytes"], "pages": p["pages"]}
            for p in pdfs
        ],
        "results": results,
    }
    print(json.dumps(summary, indent=2))


if __name__ == "__main__":
    main()
