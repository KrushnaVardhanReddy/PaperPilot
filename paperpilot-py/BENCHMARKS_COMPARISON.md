# Side-by-Side PDF Parser Benchmark

Reproducible side-by-side comparison of `usepaperpilot` (`0.11.1`, in `/tmp/pp-pypi-verify`) against popular Python PDF/document parsers (`pypdf 7.4.0`, `pymupdf 2.2`, `pymupdf4llm 2.2`, `markitdown 0.1.10`, in `/tmp/pp-bench-venv`).

- **Script**: [`paperpilot-py/benchmarks/side_by_side_benchmark.py`](benchmarks/side_by_side_benchmark.py)
- **Methodology**: Each parser runs in an isolated subprocess per fixture. `Cold (ms)` is the first in-process parse; `Warm (ms)` is the median of 5 subsequent parses; `Chunk (ms)` measures `paperpilot.chunk_rag(...)` / `pymupdf4llm.to_markdown(..., page_chunks=True)`; `Tree (ms)` measures `paperpilot.to_tree(...)`.

## Measured Results

| Fixture | Parser | Cold (ms) | Warm (ms) | Output Chars | Chunk (ms) | Tree (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `usepaperpilot (0.11.1)` | 3.11 | 0.82 | 291 | 0.79 | 1.26 |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `pypdf (7.4.0)` | 6.63 | 3.97 | 177 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `pymupdf (2.2)` | 4.53 | 1.40 | 188 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `pymupdf4llm (2.2)` | 1742.09 | 787.14 | 200 | 842.42 | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `markitdown (0.1.10)` | 19.78 | 18.13 | 199 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `usepaperpilot (0.11.1)` | 2.99 | 0.78 | 291 | 0.82 | 1.62 |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `pypdf (7.4.0)` | 6.13 | 3.88 | 177 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `pymupdf (2.2)` | 4.54 | 1.41 | 188 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `pymupdf4llm (2.2)` | 1834.26 | 798.96 | 200 | 730.81 | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `markitdown (0.1.10)` | 17.47 | 17.71 | 199 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `usepaperpilot (0.11.1)` | 3.31 | 1.06 | 375 | 1.08 | 1.76 |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `pypdf (7.4.0)` | 3.36 | 1.13 | 259 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `pymupdf (2.2)` | 4.32 | 1.32 | 286 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `pymupdf4llm (2.2)` | 479.91 | 173.54 | 23 | 151.45 | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `markitdown (0.1.10)` | 26.75 | 23.09 | 477 | — | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `usepaperpilot (0.11.1)` | 2.38 | 0.18 | 18 | 0.19 | 1.12 |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `pypdf (7.4.0)` | 2.82 | 0.58 | 18 | — | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `pymupdf (2.2)` | 3.92 | 0.65 | 19 | — | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `pymupdf4llm (2.2)` | 471.99 | 140.85 | 21 | 157.67 | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `markitdown (0.1.10)` | 8.96 | 6.18 | 20 | — | — |
| `/tmp/1706.03762.pdf` | `usepaperpilot (0.11.1)` | 176.64 | 141.21 | 42233 | 161.42 | 36.54 |
| `/tmp/1706.03762.pdf` | `pypdf (7.4.0)` | 451.71 | 418.94 | 39602 | — | — |
| `/tmp/1706.03762.pdf` | `pymupdf (2.2)` | 66.16 | 60.93 | 39512 | — | — |
| `/tmp/1706.03762.pdf` | `pymupdf4llm (2.2)` | 5341.64 | 4973.72 | 43041 | 4993.62 | — |
| `/tmp/1706.03762.pdf` | `markitdown (0.1.10)` | 1587.54 | 1600.75 | 40174 | — | — |
