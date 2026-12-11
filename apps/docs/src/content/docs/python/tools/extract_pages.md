---
title: "extract_pages / extract_pages_bytes"
description: "Python SDK reference for extract_pages."
sidebar:
  order: 20
---

**Category**: Manipulation & Pages

### What is this tool for
**Extract a subset of 1-based pages into a new PDF.**  
Creates a new PDF containing only the requested page numbers.

---

### Inputs & Outputs

```python
extract_pages(pdf: bytes, pages: list[int]) -> bytes
extract_pages_bytes(pdf: bytes, pages: list[int]) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `pages` *(`list[int]`, required)*: List of 1-based page numbers to extract.

#### Returns
- `bytes` — A new PDF containing only the extracted pages.

> **Note**: `extract_pages_bytes` is an explicit `_bytes` alias for `extract_pages` with identical parameters and return type.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

subset = paperpilot.extract_pages(pdf, [1, 3])
with open("subset.pdf", "wb") as f:
    f.write(subset)
```
