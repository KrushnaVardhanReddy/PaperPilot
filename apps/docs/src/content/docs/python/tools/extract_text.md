---
title: "extract_text / extract_text_bytes"
description: "Python SDK reference for extract_text."
sidebar:
  order: 7
---

**Category**: Extraction & RAG

### What is this tool for
**Extract plain text from a PDF, optionally for specific pages.**  
Reads text content from all pages or a specified list of 1-based page numbers.

---

### Inputs & Outputs

```python
extract_text(pdf: bytes, pages: list[int] | None = None) -> str
extract_text_bytes(pdf: bytes, pages: list[int] | None = None) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `pages` *(`list[int] | None`, default: `None`)*: Optional list of 1-based page numbers to extract. Extracts all pages when `None`.

#### Returns
- `str` — Extracted plain text.

> **Note**: `extract_text_bytes` is an explicit `_bytes` alias for `extract_text` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

text = paperpilot.extract_text(pdf, pages=[1, 2])
print(text)
```
