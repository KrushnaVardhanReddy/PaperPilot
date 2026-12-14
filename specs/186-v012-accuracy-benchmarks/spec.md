# Spec 186: Public Layout & Complex-Table Accuracy Benchmarks (`v0.12.0`)

## Overview
Define deterministic, reproducible accuracy benchmarks for PaperPilot's layout and table extraction APIs:
1. **Reading order & multi-column text extraction** (`paperpilot.to_markdown`)
2. **Heading hierarchy & `bbox` accuracy** (`paperpilot.to_tree(..., include_bbox=True)`)
3. **Table cell/row/column extraction accuracy** (`paperpilot.extract_tables(..., include_bbox=True)`)

## Ground-Truth Test Cases
To ensure zero external network dependencies and 100% deterministic ground truth, the benchmark suite uses:
- **Deterministic Synthetic PDF Fixtures** (generated in-memory / temp directory using a pure-Python PDF 1.4 builder with exact PDF text/line operators):
  1. `multi_column_reading_order.pdf`: Two-column academic-style layout with a full-width title, left-column paragraphs (ordered top-to-bottom), and right-column paragraphs (ordered top-to-bottom). Ground truth verifies that left column text appears before right column text, and token F1 / normalized Levenshtein similarity against expected reading-order text is high.
  2. `heading_hierarchy_bbox.pdf`: Document with H1 (`24pt`), H2 (`18pt`), H3 (`14pt`) headings and body paragraphs (`11pt`). Ground truth verifies heading recall, hierarchy level preservation, and valid `[x0, y0, x1, y1]` bounding boxes (`x0 < x1`, `y0 < y1`, non-negative).
  3. `complex_table_grid.pdf`: Document containing a multi-row, multi-column bordered table (header row + data rows with numeric and text cells). Ground truth verifies row/column count, cell exact-match / token F1, and valid `bbox` on extracted tables.
- **Real Repository PDF Fixture**:
  4. `paperpilot-pdf/tests/fixtures/sample.pdf`: Smoke-tested for non-empty `to_markdown` output and valid `to_tree(..., include_bbox=True)` structure.

## Deterministic Accuracy Metrics
- **Token F1**: Harmonic mean of token precision and recall (whitespace-normalized, punctuation-stripped or exact tokens).
- **Normalized Levenshtein Similarity**: `1.0 - edit_distance(a, b) / max(len(a), len(b), 1)` on normalized text.
- **Heading Recall**: Fraction of ground-truth headings found in `to_tree` output.
- **Table Cell Exact-Match & Cell F1**: Fraction of ground-truth cells matched exactly (after `.strip()`), plus cell-level token F1.
- **BBox Validity**: Fraction of returned `bbox` objects that are 4-element numeric sequences `[x0, y0, x1, y1]` with `x0 < x1` and `y0 < y1`.

## Deliverables
- `paperpilot-py/benchmarks/run_accuracy_benchmarks.py`: Runnable benchmark script outputting JSON/Markdown summary.
- `paperpilot-py/tests/test_accuracy_benchmarks.py`: Pytest regression suite asserting minimum accuracy thresholds.
- `paperpilot-py/BENCHMARKS.md`: Updated with `## Accuracy Benchmarks` containing exact observed numbers.
