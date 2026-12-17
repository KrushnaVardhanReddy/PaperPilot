# Side-by-Side PDF Parser Benchmark

Reproducible side-by-side comparison of `usepaperpilot` (`0.11.1`, in `/tmp/pp-pypi-verify`) against popular Python PDF/document parsers (`pypdf 7.4.0`, `pymupdf 2.2`, `pymupdf4llm 2.2`, `markitdown 0.1.10`, in `/tmp/pp-bench-venv`).

- **Script**: [`paperpilot-py/benchmarks/side_by_side_benchmark.py`](benchmarks/side_by_side_benchmark.py)
- **Methodology**: Each parser runs in an isolated subprocess per fixture. `Cold (ms)` is the first in-process parse; `Warm (ms)` is the median of 5 subsequent parses; `Chunk (ms)` measures `paperpilot.chunk_rag(...)` / `pymupdf4llm.to_markdown(..., page_chunks=True)`; `Tree (ms)` measures `paperpilot.to_tree(...)`.

## Measured Results

| Fixture | Parser | Cold (ms) | Warm (ms) | Output Chars | Chunk (ms) | Tree (ms) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `usepaperpilot (0.11.1)` | 3.13 | 0.86 | 291 | 0.80 | 1.55 |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `pypdf (7.4.0)` | 7.52 | 4.21 | 177 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `pymupdf (2.2)` | 4.53 | 1.46 | 188 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `pymupdf4llm (2.2)` | 1809.97 | 911.42 | 200 | 912.41 | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages-with-labels.pdf` | `markitdown (0.1.10)` | 19.40 | 15.69 | 199 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `usepaperpilot (0.11.1)` | 10.12 | 0.80 | 291 | 0.84 | 1.56 |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `pypdf (7.4.0)` | 7.06 | 6.42 | 177 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `pymupdf (2.2)` | 4.59 | 1.47 | 188 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `pymupdf4llm (2.2)` | 1875.92 | 896.67 | 200 | 864.81 | — |
| `paperpilot-pdf/tests/fixtures/qpdf/11-pages.pdf` | `markitdown (0.1.10)` | 18.25 | 15.04 | 199 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `usepaperpilot (0.11.1)` | 15.27 | 1.20 | 375 | 1.17 | 1.43 |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `pypdf (7.4.0)` | 4.73 | 1.29 | 259 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `pymupdf (2.2)` | 4.53 | 1.28 | 286 | — | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `pymupdf4llm (2.2)` | 447.44 | 187.20 | 23 | 174.30 | — |
| `paperpilot-pdf/tests/fixtures/qpdf/annotations-rotated-90.pdf` | `markitdown (0.1.10)` | 28.75 | 20.32 | 477 | — | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `usepaperpilot (0.11.1)` | 2.50 | 0.14 | 18 | 0.13 | 1.26 |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `pypdf (7.4.0)` | 3.29 | 0.65 | 18 | — | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `pymupdf (2.2)` | 4.14 | 0.77 | 19 | — | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `pymupdf4llm (2.2)` | 469.98 | 181.06 | 21 | 166.94 | — |
| `paperpilot-pdf/tests/fixtures/sample.pdf` | `markitdown (0.1.10)` | 12.14 | 5.19 | 20 | — | — |
