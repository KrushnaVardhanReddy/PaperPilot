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
to_markdown(pdf: bytes) -> str
to_markdown_bytes(pdf: bytes) -> str
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `str` — Markdown representation of the PDF.

> **Note**: `to_markdown_bytes` is an explicit `_bytes` alias for `to_markdown` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

md = paperpilot.to_markdown(pdf)
print(md)
```
