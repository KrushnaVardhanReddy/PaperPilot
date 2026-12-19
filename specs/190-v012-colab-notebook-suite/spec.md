# Spec 190: v0.12.0 Self-Contained Google Colab Notebook Suite

## Overview
Provide a suite of 7 self-contained Google Colab notebooks in `paperpilot-py/examples/` that demonstrate PaperPilot's core capabilities and AI framework integrations without requiring any local repository files or manual setup.

## Notebook Suite (`paperpilot-py/examples/`)
1. `paperpilot_edge_cases.ipynb` (existing) — Edge cases & stress tests
2. `paperpilot_benchmarks.ipynb` (existing) — Performance benchmarks
3. `paperpilot_tree_rag.ipynb` (new) — Vectorless Tree-Traversal RAG (`paperpilot.to_tree`) on a real arXiv PDF
4. `paperpilot_ai_frameworks.ipynb` (new) — LangChain (`PaperPilotLoader`), LlamaIndex (`PaperPilotReader`), and Haystack (`PaperPilotConverter`) in one notebook
5. `paperpilot_tables.ipynb` (new) — Complex table extraction (`paperpilot.extract_tables`) from a real PDF
6. `paperpilot_pii_redaction.ipynb` (new) — Deterministic PII scanning (`paperpilot.scan_pii`) & redaction (`paperpilot.redact`) on sample legal/medical text/PDF
7. `paperpilot_streaming_chunks.ipynb` (new) — Large-document `page_chunks=True` (`paperpilot.to_markdown`) & `paperpilot.chunk_rag` streaming

## Self-Contained Colab Requirements
- Every notebook MUST be valid JSON conforming to `nbformat: 4` (`nbformat_minor >= 0`).
- Every notebook MUST include `!pip install` in a code cell to install `paperpilot` (and any framework-specific packages such as `langchain-paperpilot`, `llama-index-readers-paperpilot`, `haystack-paperpilot`, `reportlab`, etc. when needed).
- Notebooks MUST NOT reference local `/home/...` paths or relative repository paths (e.g., `../`, `tests/fixtures/`, `paperpilot-py/`) that do not exist in Google Colab.
- Sample PDFs MUST be fetched from public URLs (e.g., `https://arxiv.org/pdf/...`) or generated inline in-notebook (e.g., via `reportlab` or `fpdf` or minimal valid PDF bytes).
- All `paperpilot`, `langchain_paperpilot`, `llama_index.readers.paperpilot`, and `haystack_paperpilot` symbols used MUST be real, existing APIs.

## Validation Rules (`paperpilot-py/tests/test_colab_notebooks.py`)
1. Every `.ipynb` in `paperpilot-py/examples/` parses as valid JSON with `nbformat == 4` and non-empty `cells`.
2. Every `.ipynb` contains `!pip install` in at least one code cell.
3. No `.ipynb` contains `/home/` or local repo-relative path references (`../`, `tests/fixtures/`).
4. All `paperpilot.<attr>` references in code cells correspond to real attributes on `paperpilot`.
5. All 7 required notebooks exist in `paperpilot-py/examples/`.
6. `paperpilot-py/README.md` contains "Open in Colab" badges linking to all 7 notebooks.
