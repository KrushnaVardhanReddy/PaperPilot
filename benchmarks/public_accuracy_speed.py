"""Public Accuracy & Speed Benchmarks for PaperPilot vs. PDF extraction tools.

Compares `usepaperpilot` against `docling`, `marker-pdf`, `pymupdf4llm`, and
`unstructured` on token-level precision/recall/F1, heading/table structure F1,
wall-clock speed, and peak RSS memory.
"""

from __future__ import annotations

import argparse
import dataclasses
import json
import re
import resource
import shutil
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path
from typing import Callable

DEFAULT_TOOLS = ["paperpilot", "docling", "marker", "pymupdf4llm", "unstructured"]

_TOKEN_RE = re.compile(r"[a-z0-9]+")
_HEADING_RE = re.compile(r"^\s{0,3}#{1,6}\s+(.+?)\s*#*\s*$", re.MULTILINE)
_TABLE_SEP_RE = re.compile(r"^\s*\|?(?:\s*:?-+:?\s*\|)+\s*:?-+:?\s*\|?\s*$")


@dataclasses.dataclass(frozen=True)
class BenchmarkFixture:
    name: str
    pdf_path: Path
    ground_truth: str


def tokenize(text: str) -> list[str]:
    """Normalize and tokenize text into lowercase alphanumeric tokens."""
    return _TOKEN_RE.findall(text.lower())


def extract_headings(markdown: str) -> list[str]:
    """Extract normalized heading texts from Markdown."""
    return [" ".join(tokenize(m.group(1))) for m in _HEADING_RE.finditer(markdown) if tokenize(m.group(1))]


def extract_table_cells(markdown: str) -> list[str]:
    """Extract normalized non-separator table cell texts from Markdown."""
    cells: list[str] = []
    for line in markdown.splitlines():
        stripped = line.strip()
        if "|" not in stripped or _TABLE_SEP_RE.match(stripped):
            continue
        parts = [p.strip() for p in stripped.strip("|").split("|")]
        for part in parts:
            norm = " ".join(tokenize(part))
            if norm:
                cells.append(norm)
    return cells


def _multiset_prf(gold: list[str], pred: list[str]) -> tuple[float, float, float]:
    """Compute precision, recall, and F1 over multisets (Counter)."""
    if not gold and not pred:
        return 1.0, 1.0, 1.0
    if not gold or not pred:
        return 0.0, 0.0, 0.0
    gold_counts = Counter(gold)
    pred_counts = Counter(pred)
    overlap = sum((gold_counts & pred_counts).values())
    precision = overlap / len(pred)
    recall = overlap / len(gold)
    if precision + recall == 0:
        return 0.0, 0.0, 0.0
    f1 = 2 * precision * recall / (precision + recall)
    return precision, recall, f1


def score_extraction(ground_truth: str, prediction: str) -> dict[str, float]:
    """Score predicted Markdown/text against ground truth."""
    gt_tokens = tokenize(ground_truth)
    pred_tokens = tokenize(prediction)
    tok_p, tok_r, tok_f1 = _multiset_prf(gt_tokens, pred_tokens)

    _, _, heading_f1 = _multiset_prf(extract_headings(ground_truth), extract_headings(prediction))
    _, _, table_f1 = _multiset_prf(extract_table_cells(ground_truth), extract_table_cells(prediction))

    return {
        "token_precision": tok_p,
        "token_recall": tok_r,
        "token_f1": tok_f1,
        "heading_f1": heading_f1,
        "table_f1": table_f1,
    }


def load_fixtures(fixtures_dir: Path) -> list[BenchmarkFixture]:
    """Load (pdf, ground_truth .md/.txt) pairs from a directory."""
    fixtures: list[BenchmarkFixture] = []
    for pdf_path in sorted(fixtures_dir.glob("*.pdf")):
        gt_path = pdf_path.with_suffix(".md")
        if not gt_path.exists():
            gt_path = pdf_path.with_suffix(".txt")
        if not gt_path.exists():
            continue
        fixtures.append(
            BenchmarkFixture(
                name=pdf_path.stem,
                pdf_path=pdf_path,
                ground_truth=gt_path.read_text(encoding="utf-8"),
            )
        )
    return fixtures


def run_paperpilot(pdf_path: Path) -> str:
    """Extract Markdown using usepaperpilot Python SDK or paperpilot CLI."""
    try:
        import paperpilot  # type: ignore

        if hasattr(paperpilot, "to_markdown"):
            return str(paperpilot.to_markdown(pdf_path.read_bytes()))
        if hasattr(paperpilot, "extract_markdown"):
            return str(paperpilot.extract_markdown(str(pdf_path)))
        if hasattr(paperpilot, "parse"):
            res = paperpilot.parse(str(pdf_path))
            return str(getattr(res, "markdown", res))
    except ImportError:
        pass

    cli = shutil.which("paperpilot")
    if cli:
        proc = subprocess.run(
            [cli, "parse", str(pdf_path), "--format", "markdown"],
            capture_output=True,
            text=True,
            check=True,
        )
        return proc.stdout

    raise ImportError("Neither 'usepaperpilot' Python package nor 'paperpilot' CLI is available.")


def run_docling(pdf_path: Path) -> str:
    from docling.document_converter import DocumentConverter  # type: ignore

    converter = DocumentConverter()
    result = converter.convert(str(pdf_path))
    return result.document.export_to_markdown()


def run_marker(pdf_path: Path) -> str:
    from marker.converters.pdf import PdfConverter  # type: ignore
    from marker.models import create_model_dict  # type: ignore
    from marker.output import text_from_rendered  # type: ignore

    converter = PdfConverter(artifact_dict=create_model_dict())
    rendered = converter(str(pdf_path))
    text, _, _ = text_from_rendered(rendered)
    return text


def run_pymupdf4llm(pdf_path: Path) -> str:
    import pymupdf4llm  # type: ignore

    return str(pymupdf4llm.to_markdown(str(pdf_path)))


def run_unstructured(pdf_path: Path) -> str:
    from unstructured.partition.pdf import partition_pdf  # type: ignore

    elements = partition_pdf(filename=str(pdf_path))
    return "\n\n".join(str(el) for el in elements)


TOOL_RUNNERS: dict[str, Callable[[Path], str]] = {
    "paperpilot": run_paperpilot,
    "docling": run_docling,
    "marker": run_marker,
    "pymupdf4llm": run_pymupdf4llm,
    "unstructured": run_unstructured,
}


def _current_rss_mb() -> float:
    """Return peak RSS in megabytes across self and child processes.

    Note: `ru_maxrss` is a process-lifetime high-water mark; when multiple tools
    run sequentially in-process, earlier heavy tools may elevate the reading.
    """
    self_rss = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    child_rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    rss = max(self_rss, child_rss)
    divisor = 1024 * 1024 if sys.platform == "darwin" else 1024
    return rss / divisor


def _mean(values: list[float]) -> float:
    return sum(values) / len(values) if values else 0.0


def run_benchmark(
    fixtures: list[BenchmarkFixture],
    tools: list[str] | None = None,
) -> dict:
    """Run all requested tools across fixtures and return JSON-serializable results."""
    selected_tools = tools or DEFAULT_TOOLS
    per_fixture: list[dict] = []
    summary: list[dict] = []

    for tool_name in selected_tools:
        runner = TOOL_RUNNERS.get(tool_name)
        if runner is None:
            summary.append(
                {
                    "tool": tool_name,
                    "status": "skipped",
                    "reason": "unknown tool",
                    "token_precision": None,
                    "token_recall": None,
                    "token_f1": None,
                    "heading_f1": None,
                    "table_f1": None,
                    "elapsed_s": None,
                    "peak_rss_mb": None,
                }
            )
            continue

        tool_scores: list[dict[str, float]] = []
        timings: list[float] = []
        rss_readings: list[float] = []
        skipped_reason: str | None = None

        for fx in fixtures:
            t0 = time.perf_counter()
            try:
                pred = runner(fx.pdf_path)
            except ImportError as exc:
                skipped_reason = str(exc)
                break
            elapsed = time.perf_counter() - t0
            rss_mb = _current_rss_mb()

            scores = score_extraction(fx.ground_truth, pred)
            tool_scores.append(scores)
            timings.append(elapsed)
            rss_readings.append(rss_mb)
            per_fixture.append(
                {
                    "fixture": fx.name,
                    "tool": tool_name,
                    "status": "ok",
                    "elapsed_s": round(elapsed, 4),
                    "peak_rss_mb": round(rss_mb, 2),
                    **{k: round(v, 4) for k, v in scores.items()},
                }
            )

        if skipped_reason is not None:
            summary.append(
                {
                    "tool": tool_name,
                    "status": "skipped",
                    "reason": skipped_reason,
                    "token_precision": None,
                    "token_recall": None,
                    "token_f1": None,
                    "heading_f1": None,
                    "table_f1": None,
                    "elapsed_s": None,
                    "peak_rss_mb": None,
                }
            )
        else:
            summary.append(
                {
                    "tool": tool_name,
                    "status": "ok",
                    "reason": None,
                    "token_precision": round(_mean([s["token_precision"] for s in tool_scores]), 4),
                    "token_recall": round(_mean([s["token_recall"] for s in tool_scores]), 4),
                    "token_f1": round(_mean([s["token_f1"] for s in tool_scores]), 4),
                    "heading_f1": round(_mean([s["heading_f1"] for s in tool_scores]), 4),
                    "table_f1": round(_mean([s["table_f1"] for s in tool_scores]), 4),
                    "elapsed_s": round(sum(timings), 4),
                    "peak_rss_mb": round(max(rss_readings, default=0.0), 2),
                }
            )

    return {"summary": summary, "per_fixture": per_fixture}


def format_markdown_table(summary: list[dict]) -> str:
    """Render benchmark summary rows as a GitHub-flavored Markdown table."""
    lines = [
        "| Tool | Status | Precision | Recall | Token F1 | Heading F1 | Table F1 | Time (s) | Peak RSS (MB) |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for row in summary:
        if row["status"] != "ok":
            lines.append(f"| {row['tool']} | {row['status']} | - | - | - | - | - | - | - |")
        else:
            lines.append(
                f"| {row['tool']} | {row['status']} | "
                f"{row['token_precision']:.4f} | {row['token_recall']:.4f} | "
                f"{row['token_f1']:.4f} | {row['heading_f1']:.4f} | "
                f"{row['table_f1']:.4f} | {row['elapsed_s']:.4f} | {row['peak_rss_mb']:.2f} |"
            )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Run PaperPilot public accuracy & speed benchmarks.")
    parser.add_argument("--fixtures-dir", type=Path, required=True, help="Directory with .pdf and .md/.txt pairs.")
    parser.add_argument("--tools", nargs="+", default=DEFAULT_TOOLS, help="Tools to benchmark.")
    parser.add_argument("--json-out", type=Path, default=None, help="Optional path to write JSON results.")
    args = parser.parse_args(argv)

    fixtures = load_fixtures(args.fixtures_dir)
    if not fixtures:
        print(f"No PDF+ground-truth fixtures found in {args.fixtures_dir}", file=sys.stderr)
        return 1

    results = run_benchmark(fixtures=fixtures, tools=args.tools)
    print(format_markdown_table(results["summary"]))

    if args.json_out is not None:
        args.json_out.parent.mkdir(parents=True, exist_ok=True)
        args.json_out.write_text(json.dumps(results, indent=2), encoding="utf-8")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
