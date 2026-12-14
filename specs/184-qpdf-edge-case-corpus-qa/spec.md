# Spec 184: QPDF Edge-Case Corpus QA

## Overview
Curate a representative 20-file subset of QPDF's edge-case PDF test suite (`paperpilot-pdf/tests/fixtures/qpdf/`, 112 KB total) and run a multi-tool regression suite (`paperpilot-py/tests/test_qpdf_corpus.py`) across 25 `paperpilot` Python tools plus differential checks against `qpdf` CLI (`qpdf 11.9.0`).

## Fixtures (20 PDFs, 112 KB)
- **Valid / Multi-page / Annotations / Linearized / Object Streams**: `11-pages.pdf`, `11-pages-with-labels.pdf`, `annotations-no-acroform.pdf`, `annotations-rotated-90.pdf`, `compress-objstm-xref.pdf`, `lin0.pdf`, `minimal.pdf`, `no-contents.pdf`, `page-with-no-resources.pdf`
- **Encrypted / 0-Page**: `20-pages.pdf` (encrypted), `empty.pdf` (0 pages)
- **Malformed / Repairable / Corrupt**: `bad1.pdf`, `bad2.pdf`, `bad-token-startxref.pdf`, `issue-141a.pdf`, `issue-263.pdf`, `no-space-in-xref.pdf`, `object-stream-length-loop.pdf`, `update-in-unresolved-objstm.pdf`, `xref-errors.pdf`

## Tools Covered (25)
`info_bytes`, `to_markdown`, `document_to_markdown`, `chunk_rag`, `to_tree`, `to_json`, `to_html`, `extract_text`, `extract_tables`, `extract_patterns`, `scan_pii`, `redact`, `sanitize`, `compress`, `split`, `merge`, `rotate`, `flatten`, `linearize`, `repair`, `validate`, `bookmarks`, `hash_pdf`, `cleanup`, `dedup_streams`.

## Differential Tests (`qpdf 11.9.0`)
- `test_differential_page_count_vs_qpdf`: Compares `paperpilot.info_bytes()["page_count"]` vs `qpdf --show-npages` on all 9 valid non-encrypted fixtures.
- `test_differential_validate_vs_qpdf_check`: Compares `paperpilot.validate()` vs `qpdf --check` on all 9 valid non-encrypted fixtures.

## Results & Findings
- **494 passed, 25 deselected** (`-k "not object-stream-length-loop"`) in 1.31s.
- **Known Bug Found**: `object-stream-length-loop.pdf` triggers a **SIGSEGV (exit code 139)** in `paperpilot.info_bytes()` (and other tools) due to infinite recursion / stack overflow when resolving an object stream whose `/Length` forms a cycle.
- **Differential Comparison**: 100% agreement between `paperpilot` and `qpdf 11.9.0` on all 9 valid non-encrypted fixtures (`page_count` and `validate`). Note: `empty.pdf` (0 pages) passes `qpdf --check` but is marked `valid: False` by `paperpilot.validate()`.
