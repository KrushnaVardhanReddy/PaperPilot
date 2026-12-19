#!/usr/bin/env python3
"""Reproducible side-by-side benchmark: usepaperpilot vs Python PDF/document parsers.

Usage:
    python3 paperpilot-py/benchmarks/side_by_side_benchmark.py

Optional fixtures:
    - QPDF corpus: `paperpilot-pdf/tests/fixtures/qpdf/*.pdf` (see `scripts/` or QPDF repo)
    - Attention paper: `curl -L -o /tmp/1706.03762.pdf https://arxiv.org/pdf/1706.03762`
"""

from __future__ import annotations

import argparse
import json
import os
import statistics
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
FIXTURES_DIR = REPO_ROOT / "paperpilot-pdf" / "tests" / "fixtures"

DEFAULT_PDFS = [
    p
    for p in [
        FIXTURES_DIR / "sample.pdf",
        FIXTURES_DIR / "qpdf" / "11-pages-with-labels.pdf",
        FIXTURES_DIR / "qpdf" / "11-pages.pdf",
        FIXTURES_DIR / "qpdf" / "annotations-rotated-90.pdf",
        Path("/tmp/1706.03762.pdf"),
    ]
    if p.exists()
]

WARM_RUNS = 5


def _bench_paperpilot_text(pdf_path: str) -> dict:
    import paperpilot

    def _read_bytes() -> bytes:
        return Path(pdf_path).read_bytes()

    t0 = time.perf_counter()
    out = paperpilot.to_markdown(_read_bytes())
    cold_ms = (time.perf_counter() - t0) * 1000.0

    warm_times = []
    for _ in range(WARM_RUNS):
        t0 = time.perf_counter()
        out = paperpilot.to_markdown(_read_bytes())
        warm_times.append((time.perf_counter() - t0) * 1000.0)

    t0 = time.perf_counter()
    chunks = paperpilot.chunk_rag(_read_bytes())
    chunk_ms = (time.perf_counter() - t0) * 1000.0

    t0 = time.perf_counter()
    tree = paperpilot.to_tree(pdf_path)
    tree_ms = (time.perf_counter() - t0) * 1000.0

    return {
        "parser": f"usepaperpilot ({paperpilot.__version__})",
        "cold_ms": round(cold_ms, 2),
        "warm_ms": round(statistics.median(warm_times), 2),
        "chars": len(out),
        "chunk_ms": round(chunk_ms, 2),
        "tree_ms": round(tree_ms, 2),
        "chunks_count": len(chunks) if isinstance(chunks, list) else None,
        "tree_len": len(tree) if hasattr(tree, "__len__") else None,
    }


def _bench_pypdf(pdf_path: str) -> dict:
    import pypdf

    def _run():
        reader = pypdf.PdfReader(pdf_path)
        return "\n".join(page.extract_text() or "" for page in reader.pages)

    t0 = time.perf_counter()
    out = _run()
    cold_ms = (time.perf_counter() - t0) * 1000.0

    warm_times = []
    for _ in range(WARM_RUNS):
        t0 = time.perf_counter()
        out = _run()
        warm_times.append((time.perf_counter() - t0) * 1000.0)

    return {
        "parser": f"pypdf ({pypdf.__version__})",
        "cold_ms": round(cold_ms, 2),
        "warm_ms": round(statistics.median(warm_times), 2),
        "chars": len(out),
        "chunk_ms": None,
        "tree_ms": None,
    }


def _bench_pymupdf(pdf_path: str) -> dict:
    import fitz

    def _run():
        with fitz.open(pdf_path) as doc:
            return "\n".join(page.get_text() for page in doc)

    t0 = time.perf_counter()
    out = _run()
    cold_ms = (time.perf_counter() - t0) * 1000.0

    warm_times = []
    for _ in range(WARM_RUNS):
        t0 = time.perf_counter()
        out = _run()
        warm_times.append((time.perf_counter() - t0) * 1000.0)

    return {
        "parser": f"pymupdf ({fitz.__version__})",
        "cold_ms": round(cold_ms, 2),
        "warm_ms": round(statistics.median(warm_times), 2),
        "chars": len(out),
        "chunk_ms": None,
        "tree_ms": None,
    }


def _bench_pymupdf4llm(pdf_path: str) -> dict:
    import pymupdf4llm

    t0 = time.perf_counter()
    out = pymupdf4llm.to_markdown(pdf_path)
    cold_ms = (time.perf_counter() - t0) * 1000.0

    warm_times = []
    for _ in range(WARM_RUNS):
        t0 = time.perf_counter()
        out = pymupdf4llm.to_markdown(pdf_path)
        warm_times.append((time.perf_counter() - t0) * 1000.0)

    t0 = time.perf_counter()
    chunks = pymupdf4llm.to_markdown(pdf_path, page_chunks=True)
    chunk_ms = (time.perf_counter() - t0) * 1000.0

    return {
        "parser": f"pymupdf4llm ({getattr(pymupdf4llm, '__version__', 'installed')})",
        "cold_ms": round(cold_ms, 2),
        "warm_ms": round(statistics.median(warm_times), 2),
        "chars": len(out),
        "chunk_ms": round(chunk_ms, 2),
        "tree_ms": None,
        "chunks_count": len(chunks) if isinstance(chunks, list) else None,
    }


def _bench_markitdown(pdf_path: str) -> dict:
    from importlib.metadata import version
    from markitdown import MarkItDown

    md = MarkItDown()

    t0 = time.perf_counter()
    res = md.convert(pdf_path)
    cold_ms = (time.perf_counter() - t0) * 1000.0
    out = res.text_content or ""

    warm_times = []
    for _ in range(WARM_RUNS):
        t0 = time.perf_counter()
        res = md.convert(pdf_path)
        warm_times.append((time.perf_counter() - t0) * 1000.0)
        out = res.text_content or ""

    return {
        "parser": f"markitdown ({version('markitdown')})",
        "cold_ms": round(cold_ms, 2),
        "warm_ms": round(statistics.median(warm_times), 2),
        "chars": len(out),
        "chunk_ms": None,
        "tree_ms": None,
    }


RUNNERS = {
    "usepaperpilot": _bench_paperpilot_text,
    "pypdf": _bench_pypdf,
    "pymupdf": _bench_pymupdf,
    "pymupdf4llm": _bench_pymupdf4llm,
    "markitdown": _bench_markitdown,
}


def run_worker(parser_name: str, pdf_path: str) -> None:
    fn = RUNNERS[parser_name]
    result = fn(pdf_path)
    print(json.dumps(result))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--worker", choices=list(RUNNERS.keys()), default=None)
    parser.add_argument("--pdf", default=None)
    parser.add_argument(
        "--pp-python",
        default="/tmp/pp-pypi-verify/bin/python",
        help="Python interpreter with usepaperpilot installed",
    )
    parser.add_argument(
        "--bench-python",
        default="/tmp/pp-bench-venv/bin/python",
        help="Python interpreter with comparison parsers installed",
    )
    args = parser.parse_args()

    if args.worker:
        run_worker(args.worker, args.pdf)
        return

    all_rows = []
    for pdf in DEFAULT_PDFS:
        try:
            rel_pdf = str(pdf.relative_to(REPO_ROOT))
        except ValueError:
            rel_pdf = str(pdf)
        jobs = [
            ("usepaperpilot", args.pp_python),
            ("pypdf", args.bench_python),
            ("pymupdf", args.bench_python),
            ("pymupdf4llm", args.bench_python),
            ("markitdown", args.bench_python),
        ]
        for name, py_bin in jobs:
            if not Path(py_bin).exists():
                print(
                    f"Setup error: interpreter {py_bin!r} for {name!r} not found.",
                    file=sys.stderr,
                )
                continue
            proc = subprocess.run(
                [py_bin, __file__, "--worker", name, "--pdf", str(pdf)],
                capture_output=True,
                text=True,
                check=True,
            )
            data = json.loads(proc.stdout.strip().splitlines()[-1])
            data["fixture"] = rel_pdf
            all_rows.append(data)

    if not all_rows:
        print(
            "Setup error: no benchmark jobs ran (check --pp-python / --bench-python).",
            file=sys.stderr,
        )
        sys.exit(1)

    print(json.dumps(all_rows, indent=2))


if __name__ == "__main__":
    main()
