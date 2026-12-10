---
title: "delete_pages"
description: "Python SDK reference for delete_pages."
sidebar:
  order: 18
---

**Category**: Manipulation & Pages

### What is this tool for
**Remove specified 1-based pages from a PDF.**  
Deletes the given page numbers and returns a new PDF with the remaining pages.

---

### Inputs & Outputs

```python
delete_pages(pdf: bytes, pages: list[int]) -> bytes
```

#### Parameters
- `pdf` *(`bytes`, required)*: Input PDF document as raw `bytes`.
- `pages` *(`list[int]`, required)*: List of 1-based page numbers to remove.

#### Returns
- `bytes` — The PDF with specified pages removed.

---

### How to use

```python
import paperpilot

with open("document.pdf", "rb") as f:
    pdf = f.read()

trimmed = paperpilot.delete_pages(pdf, [2, 4])
with open("trimmed.pdf", "wb") as f:
    f.write(trimmed)
```
