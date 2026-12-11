---
title: "search"
description: "Python SDK reference for search."
sidebar:
  order: 24
---

**Category**: Extraction & RAG

### What is this tool for
**Search a PDF for a query string and return matching 1-based page numbers.**  
Scans all pages for occurrences of `query` and returns the list of matching page numbers.

---

### Inputs & Outputs

```python
search(pdf: bytes, query: str) -> list[int]
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `query` *(`str`, required)*: Search query string.

#### Returns
- `list[int]` — 1-based page numbers where `query` was found.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

pages = paperpilot.search(pdf, "invoice")
print("Found on pages:", pages)
```
