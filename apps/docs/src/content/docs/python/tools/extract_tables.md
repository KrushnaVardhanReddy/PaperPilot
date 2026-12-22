---
title: "extract_tables"
description: "Python SDK reference for extract_tables."
sidebar:
  order: 23
---

**Category**: Extraction & RAG

### What is this tool for
**Extract tables from a PDF as JSON or CSV.**  
Detects tabular structures in PDF pages and serializes them in the requested format.

---

### Inputs & Outputs

```python
extract_tables(pdf: bytes, format: str = "json", pages: str | None = None, include_bbox: bool = False) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `format` *(`str`, default: `"json"`)*: Output format (`"json"` or `"csv"`).
- `pages` *(`str | None`, default: `None`)*: Optional page range string (e.g. `"1-3"`).
- `include_bbox` *(`bool`, default: `False`)*: *(v0.13.0+, Spec 200)* When `True`, returns JSON including bounding-box citations (`bbox: { page, x, y, w, h }`).

#### Returns
- `str` — Extracted tables serialized as JSON or CSV (with `bbox: { page, x, y, w, h }` metadata in JSON when `include_bbox=True`).

---

### How to use

```python
import paperpilot

with open("report.pdf", "rb") as f:
    pdf = f.read()

tables_json = paperpilot.extract_tables(pdf, format="json", pages="1-3")
print(tables_json)

# With bounding-box citations (returns JSON with bbox: { page, x, y, w, h })
tables_with_bbox = paperpilot.extract_tables(pdf, format="json", pages="1-3", include_bbox=True)
print(tables_with_bbox)
```
