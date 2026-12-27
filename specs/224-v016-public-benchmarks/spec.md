# Spec 224: Public Accuracy & Speed Benchmarks (`v0.16.0`)

## Overview
Provide a reproducible, self-contained public benchmark suite (`benchmarks/public_accuracy_speed.py`) and an interactive Google Colab notebook (`benchmarks/PaperPilot_Public_Benchmarks.ipynb`) that compare `usepaperpilot` against popular PDF-to-Markdown/text extraction tools (`docling`, `marker-pdf`, `pymupdf4llm`, `unstructured`) on precision, recall, F1, wall-clock speed, and peak RSS memory.

## Goals
1. **Deterministic Accuracy Scoring**:
   - Token-level precision, recall, and F1 against ground-truth Markdown/text.
   - Heading-structure and table-structure F1 scoring.
2. **Performance Measurement**:
   - Wall-clock execution time (seconds) and peak RSS memory (MB) per tool.
3. **Graceful Optional Dependencies**:
   - Always run `paperpilot` (via `usepaperpilot` Python SDK or `paperpilot` CLI).
   - Gracefully skip any competitor (`docling`, `marker`, `pymupdf4llm`, `unstructured`) that is not installed, recording `status: "skipped"` without failing the benchmark run.
4. **Reproducible Output**:
   - Emit structured JSON results and a formatted Markdown summary table.
5. **Google Colab Notebook**:
   - Provide `benchmarks/PaperPilot_Public_Benchmarks.ipynb` with install cells, fixture setup, benchmark execution, and summary table/chart rendering so anyone can run it in Colab.

## Non-Goals
- Modifying core Rust crates or Python SDK internals.
- Requiring all competitor libraries to be installed in CI.
