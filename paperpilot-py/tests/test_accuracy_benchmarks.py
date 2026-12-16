"""Regression tests for PaperPilot layout and table accuracy benchmarks."""

from __future__ import annotations

import sys
from pathlib import Path

# Allow importing from paperpilot-py/benchmarks
BENCHMARKS_DIR = Path(__file__).resolve().parent.parent / "benchmarks"
if str(BENCHMARKS_DIR) not in sys.path:
    sys.path.insert(0, str(BENCHMARKS_DIR))

from run_accuracy_benchmarks import run_all_benchmarks  # noqa: E402


def test_reading_order_multi_column_accuracy():
    results = run_all_benchmarks()
    ro = results["reading_order"]
    assert ro["token_f1"] >= 0.85, f"Reading order token F1 too low: {ro}"
    assert ro["levenshtein_similarity"] >= 0.80, f"Levenshtein too low: {ro}"
    assert ro["column_order_preserved"] is True


def test_heading_hierarchy_and_bbox_accuracy():
    results = run_all_benchmarks()
    hh = results["heading_hierarchy"]
    assert hh["heading_recall"] >= 0.80, f"Heading recall too low: {hh}"
    assert hh["bbox_validity"] >= 0.90, f"BBox validity too low: {hh}"


def test_table_extraction_accuracy():
    results = run_all_benchmarks()
    tbl = results["table_extraction"]
    assert tbl["cell_exact_match"] >= 0.65, f"Cell exact match too low: {tbl}"
    assert tbl["cell_f1"] >= 0.85, f"Cell F1 too low: {tbl}"
    assert tbl["bbox_validity"] >= 0.90, f"Table bbox validity too low: {tbl}"


def test_real_fixture_smoke():
    results = run_all_benchmarks()
    real = results["real_fixture_sample"]
    assert real["markdown_non_empty"] is True
    assert real["tree_valid"] is True
