# PaperPilot Python (`paperpilot`) Benchmarks

Benchmarks of the `paperpilot` Python module against real PDF fixtures in this repository.

## Environment

- **PaperPilot Version**: `0.10.0`
- **Python**: `3.12.12`
- **Platform**: `Linux-7.0.0-44-generic-x86_64-with-glibc2.39`
- **Architecture**: `x86_64` (20 CPUs)
- **Methodology**: 2 warmup iterations + 10 timed iterations per PDF using `time.perf_counter()`.

## Real PDF Fixtures Used

| Fixture | Path | Size (bytes) | Pages |
| --- | --- | ---: | ---: |
| `sample_tiny.pdf` | `paperpilot-pdf/tests/fixtures/sample.pdf` | 541 | 1 |
| `slides_8_pages.pdf` | `ManaulTestingFixtures/pdf_nup/Input/slides_8_pages.pdf` | 8,233 | 8 |
| `sample_web.pdf` | `apps/web/public/samples/sample.pdf` | 29,583 | 1 |
| `pr_211_ast.pdf` | `eval_docx/PR_211_pdf_oxide_ast.pdf` | 39,079 | 1 |
| `get_started_smallpdf.pdf` | `fixtures/Get_Started_With_Smallpdf.pdf` | 69,173 | 1 |

## Benchmark Results

Median and mean times are aggregated across all 5 real PDF fixtures (throughput is total bytes/pages divided by total median time).

| Tool | Median (ms) | Mean (ms) | Throughput (MB/s) | Throughput (pages/s) | Notes |
| --- | ---: | ---: | ---: | ---: | --- |
| `info` | 1.146 | 1.084 | 26.56 | 2279.7 | bytes |
| `info_bytes` | 1.248 | 1.044 | 25.32 | 2172.9 | bytes |
| `extract_text` | 3.159 | 2.696 | 10.48 | 899.4 | bytes |
| `extract_text_bytes` | 3.160 | 2.687 | 10.54 | 904.2 | bytes |
| `to_markdown` | 3.196 | 2.678 | 10.54 | 904.3 | bytes |
| `to_markdown_bytes` | 3.183 | 2.686 | 10.54 | 904.9 | bytes |
| `document_to_markdown` | 3.211 | 2.697 | 10.45 | 896.6 | bytes |
| `document_to_markdown_bytes` | 3.273 | 2.741 | 10.34 | 887.3 | bytes |
| `chunk_rag` | 3.182 | 2.674 | 10.53 | 903.4 | bytes |
| `chunk_rag_bytes` | 3.175 | 2.671 | 10.54 | 904.3 | bytes |
| `to_tree` | 0.681 | 0.834 | 35.42 | 3040.1 | path |
| `to_tree_bytes` | 1.386 | 1.333 | 21.13 | 1813.5 | bytes |
| `to_json` | 1.392 | 1.184 | 24.05 | 2064.4 | bytes |
| `to_html` | 4.962 | 44.377 | 0.64 | 54.8 | bytes |
| `to_epub` | 1.129 | 1.328 | 22.45 | 1927.2 | bytes |
| `extract_tables` | 5.261 | 44.981 | 0.63 | 54.1 | bytes |
| `extract_patterns` | 3.839 | 22.570 | 1.26 | 108.5 | bytes |
| `scan_pii` | 2.328 | 2.981 | 10.49 | 900.4 | bytes |
| `redact` | 2.697 | 2.672 | 10.62 | 911.9 | bytes |
| `redact_bytes` | 2.694 | 2.748 | 10.55 | 905.4 | bytes |
| `sanitize` | 0.672 | 0.568 | 50.86 | 4365.3 | bytes |
| `sanitize_bytes` | 0.565 | 0.513 | 58.41 | 5012.9 | bytes |
| `compress` | 0.620 | 0.604 | 49.18 | 4220.6 | bytes |
| `compress_bytes` | 0.680 | 0.608 | 50.24 | 4312.3 | bytes |
| `split` | 0.820 | 1.395 | 19.57 | 1679.7 | bytes |
| `split_bytes` | 1.526 | 1.649 | 17.33 | 1487.3 | bytes |
| `merge` | 2.661 | 2.476 | 11.00 | 943.7 | 2x bytes |
| `merge_bytes` | 1.897 | 1.804 | 15.79 | 1355.4 | 2x bytes |
| `rotate` | 0.865 | 1.007 | 28.36 | 2433.7 | bytes |
| `rotate_bytes` | 1.075 | 0.872 | 33.39 | 2865.7 | bytes |
| `hash_pdf` | 0.619 | 0.548 | 49.73 | 4267.9 | path |
| `validate` | 1.038 | 0.868 | 32.92 | 2825.5 | bytes |
| `repair` | 0.657 | 1.019 | 28.04 | 2406.3 | bytes |
| `repair_bytes` | 1.142 | 1.002 | 27.39 | 2350.4 | bytes |
| `linearize` | 0.662 | 0.644 | 44.63 | 3830.5 | bytes |
| `dedup_streams` | 1.032 | 1.189 | 25.78 | 2212.5 | bytes |
| `flatten` | 0.911 | 0.928 | 33.50 | 2875.4 | bytes |
| `encrypt` | 0.948 | 1.013 | 29.89 | 2565.7 | bytes |
| `encrypt_bytes` | 0.797 | 0.690 | 42.03 | 3607.0 | bytes |
| `watermark` | 0.615 | 0.609 | 49.63 | 4259.7 | bytes |
| `watermark_bytes` | 0.601 | 0.603 | 48.93 | 4199.3 | bytes |
| `bates` | 0.638 | 0.786 | 40.64 | 3487.6 | bytes |
| `page_numbers` | 0.787 | 0.844 | 36.68 | 3148.5 | bytes |
| `header_footer` | 0.520 | 0.538 | 54.56 | 4682.6 | bytes |
| `search` | 1.494 | 1.459 | 18.43 | 1581.8 | bytes |
| `classify` | 1.691 | 2.109 | 14.85 | 1274.1 | bytes |
| `bookmarks` | 0.838 | 0.782 | 35.99 | 3089.1 | bytes |
| `decrypt / decrypt_bytes` | 0.831 | 0.884 | 9.10 | 9622.0 | slides_8_pages.pdf (encrypted) |

## Accuracy Benchmarks

Deterministic layout, heading hierarchy, and table extraction accuracy benchmarks (`paperpilot-py/benchmarks/run_accuracy_benchmarks.py`):

| Benchmark | Metric | Observed Value |
| --- | --- | ---: |
| Reading Order & Multi-Column (`to_markdown`) | Token F1 | 1.0000 |
| Reading Order & Multi-Column (`to_markdown`) | Normalized Levenshtein Similarity | 1.0000 |
| Reading Order & Multi-Column (`to_markdown`) | Column Order Preserved | `true` |
| Heading Hierarchy & BBox (`to_tree(..., include_bbox=True)`) | Heading Recall | 1.0000 |
| Heading Hierarchy & BBox (`to_tree(..., include_bbox=True)`) | BBox Validity | 1.0000 |
| Table Extraction (`extract_tables`) | Cell Exact-Match | 0.6667 |
| Table Extraction (`extract_tables`) | Cell Token F1 | 0.8696 |
| Table Extraction (`extract_tables`) | BBox Validity | 1.0000 |
| Real Fixture (`sample.pdf`) | Markdown Non-Empty / Tree Valid | `true` / `true` |

Reproduce accuracy benchmarks and regression tests:

```bash
PYTHONPATH=paperpilot-py/python /tmp/pp-lc-venv/bin/python paperpilot-py/benchmarks/run_accuracy_benchmarks.py
PYTHONPATH=paperpilot-py/python /tmp/pp-lc-venv/bin/pytest paperpilot-py/tests/test_accuracy_benchmarks.py
```

## How to Reproduce

```bash
PYTHONPATH=paperpilot-py/python python3 paperpilot-py/benchmarks/run_benchmarks.py
```
