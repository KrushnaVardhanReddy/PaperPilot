---
title: "split_by_outline"
description: "Python SDK reference for split_by_outline."
sidebar:
  order: 50
---

**Category**: Manipulation & Pages

### What is this tool for
**Split a PDF using its bookmark outline.**  
Uses top-level bookmarks/outline entries to partition the PDF.

---

### Inputs & Outputs

```python
split_by_outline(pdf: bytes) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.

#### Returns
- `bytes` — Resulting PDF output.

---

### How to use

```python
import paperpilot

with open("book.pdf", "rb") as f:
    pdf = f.read()

split_pdf = paperpilot.split_by_outline(pdf)
with open("split_outline.pdf", "wb") as f:
    f.write(split_pdf)
```
