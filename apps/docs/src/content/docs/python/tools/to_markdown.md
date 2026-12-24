---
title: "to_markdown / to_markdown_bytes"
description: "Python SDK reference for to_markdown."
sidebar:
  order: 6
---

**Category**: Extraction & RAG

### What is this tool for
**Convert PDF content into clean Markdown.**  
Extracts text, headings, and document structure from a PDF and formats it as Markdown.

---

### Inputs & Outputs

```python
to_markdown(
    pdf: bytes,
    format: str | None = None,
    page_chunks: bool = False,
    split_pages: bool = False,
    pages: str | None = None,
    include_bbox: bool = False,
    extract_math: bool = False,
    extract_figures: bool = False,
) -> str | list[str] | Iterator[dict]
to_markdown_bytes(data: bytes, format: str | None = None) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `include_bbox` *(`bool`, default: `False`)*: *(v0.13.0+, Spec 200)* Supported on `to_markdown` and `document_to_markdown`. When `True`, returns JSON with a `markdown` field and a `bboxes` array (`{"markdown": ..., "bboxes": [...]}`).
- `extract_math` *(`bool`, default: `False`)*: *(v0.14.0+, Spec 210)* Supported on `to_markdown` and `document_to_markdown`. When `True`, extracts LaTeX equations from PDF inputs and appends them under a `## Extracted Equations` section (or includes an `equations` array in the JSON output when `include_bbox=True`). Can be combined with `pages` to filter equations to the selected pages.
- `extract_figures` *(`bool`, default: `False`)*: *(v0.14.0+, Spec 213)* Supported on `to_markdown` and `document_to_markdown`. When `True`, extracts figure captions and bounding boxes from PDF inputs and appends them under a `## Figures` section (or includes a `figures` array in the JSON output when `include_bbox=True`). Can be combined with `pages` to filter figures to the selected pages.

#### Returns
- `str` — Markdown representation of the PDF (default), or a JSON string containing `markdown` and a `bboxes` array when `include_bbox=True`.
- `list[str]` — List of per-page Markdown strings when `split_pages=True` (and `page_chunks=False`). Combining `split_pages=True` with `extract_math=True` raises `ValueError`.
- `Iterator[dict]` — Iterator of page dictionaries when `page_chunks=True` (takes precedence over `split_pages=True`, returning an iterator even when both are `True`).

> **Note**: `to_markdown_bytes` accepts `(data, format=None)` and does not expose `include_bbox`. `format` selects the *input* format (`None` auto-detects PDF bytes; passing `"markdown"` treats the input as Markdown). Use `to_markdown(..., include_bbox=True)` or `document_to_markdown(..., include_bbox=True)` for bounding-box citations.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

md = paperpilot.to_markdown(pdf)
print(md)

# With bounding-box citations (returns JSON with markdown and a bboxes array)
md_with_bbox = paperpilot.to_markdown(pdf, include_bbox=True)
print(md_with_bbox)
```
